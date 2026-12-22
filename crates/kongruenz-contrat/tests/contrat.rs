//! Gate `contrat` (story 0.2, ADR-013) : le contrat écrit et le code sont tenus égaux.
//!
//! Pour chaque type de `docs/contrat/schemas/` : chaque exemple `valide-*` est accepté et chaque
//! `invalide-*` refusé, **par le schéma et par serde** ; un désaccord entre les deux est une dérive
//! et fait échouer le test (`@edge`). Chaque exemple valide, augmenté d'un champ inconnu, doit être
//! refusé des deux côtés (`@negative`). Un contrôle statique refuse un type de charge sans
//! `deny_unknown_fields` ou avec un champ `String` non contraint (`@security`).
//! L'OS d'entité (contrat 0.5.0) a ses tests propres dans `contrat/entite.rs`.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::many_single_char_names,
    reason = "cible de test : un échec de lecture ou d'assertion est l'échec voulu du gate"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use kongruenz_contrat::{Accuse, Commande, Deploiement, Fait, PageFaits, Refus, Verification};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[path = "contrat/entite.rs"]
mod entite;

type Lecteur = fn(&Value) -> Result<Value, String>;

fn lire<T: DeserializeOwned + serde::Serialize>(v: &Value) -> Result<Value, String> {
    let t: T = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    serde_json::to_value(&t).map_err(|e| e.to_string())
}

/// Un type Rust par schéma ; un schéma sans type (ou l'inverse) fait échouer le gate.
fn registre() -> BTreeMap<&'static str, Lecteur> {
    BTreeMap::from([
        ("Accuse", lire::<Accuse> as Lecteur),
        ("Commande", lire::<Commande> as Lecteur),
        ("Deploiement", lire::<Deploiement> as Lecteur),
        ("Fait", lire::<Fait> as Lecteur),
        ("PageFaits", lire::<PageFaits> as Lecteur),
        ("Refus", lire::<Refus> as Lecteur),
        ("Verification", lire::<Verification> as Lecteur),
    ])
}

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json(p: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn validateur(schema: &Value) -> jsonschema::Validator {
    jsonschema::options()
        .should_validate_formats(true)
        .build(schema)
        .unwrap_or_else(|e| panic!("schéma invalide : {e}"))
}

/// Les schémas présents, par nom de type (`Commande.1.json` → `Commande`).
fn schemas() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    for f in fs::read_dir(racine().join("docs/contrat/schemas")).unwrap() {
        let p = f.unwrap().path();
        let nom = p.file_name().unwrap().to_string_lossy().to_string();
        let ty = nom.split('.').next().unwrap().to_string();
        m.insert(ty, json(&p));
    }
    m
}

#[test]
fn chaque_schema_a_son_type_et_reciproquement() {
    let s: Vec<String> = schemas().into_keys().collect();
    let r: Vec<String> = registre().into_keys().map(String::from).collect();
    assert_eq!(s, r, "schémas et types Rust du contrat diffèrent");
}

#[test]
fn exemples_et_contre_exemples_d_accord_des_deux_cotes() {
    let registre = registre();
    let mut ecarts = Vec::new();
    let mut joues = 0;
    for (ty, schema) in schemas() {
        let v = validateur(&schema);
        let lire = registre[ty.as_str()];
        let dossier = racine().join("docs/contrat/exemples").join(&ty);
        let mut fichiers: Vec<_> = fs::read_dir(&dossier)
            .unwrap_or_else(|e| panic!("{}: {e}", dossier.display()))
            .map(|f| f.unwrap().path())
            .collect();
        fichiers.sort();
        let (mut ok, mut ko) = (0, 0);
        for p in fichiers {
            let nom = p.file_stem().unwrap().to_string_lossy().to_string();
            let attendu = if nom.starts_with("valide-") {
                ok += 1;
                true
            } else if nom.starts_with("invalide-") {
                ko += 1;
                false
            } else {
                panic!(
                    "{}: le nom doit commencer par valide- ou invalide-",
                    p.display()
                );
            };
            let inst = json(&p);
            let par_schema = v.is_valid(&inst);
            let par_serde = lire(&inst);
            joues += 1;
            if par_schema != attendu {
                ecarts.push(format!("{ty}/{nom} : schéma {}", dit(par_schema)));
            }
            if par_serde.is_ok() != attendu {
                ecarts.push(format!(
                    "{ty}/{nom} : serde {} ({:?})",
                    dit(par_serde.is_ok()),
                    par_serde.as_ref().err()
                ));
            }
            if let Ok(relu) = par_serde {
                // Aller-retour : ce que le code réécrit reste conforme au schéma et égal à l'entrée.
                if !v.is_valid(&relu) || relu != inst {
                    ecarts.push(format!(
                        "{ty}/{nom} : l'aller-retour serde change le message"
                    ));
                }
            }
            if attendu {
                let mut plus = inst.clone();
                plus.as_object_mut()
                    .unwrap()
                    .insert("champ_inconnu".into(), Value::Bool(true));
                if v.is_valid(&plus) || lire(&plus).is_ok() {
                    ecarts.push(format!("{ty}/{nom} + champ inconnu : accepté"));
                }
            }
        }
        assert!(
            ok > 0 && ko > 0,
            "{ty} : il faut au moins un exemple et un contre-exemple"
        );
    }
    assert!(
        ecarts.is_empty(),
        "{joues} cas, dérives :\n  {}",
        ecarts.join("\n  ")
    );
}

const fn dit(accepte: bool) -> &'static str {
    if accepte { "accepte" } else { "refuse" }
}

/// `@security` : chaque type désérialisable du contrat est fermé, et aucun champ n'est un texte libre.
#[test]
fn types_de_charge_fermes_et_sans_texte_libre() {
    let source = include_str!("../src/lib.rs");
    let fautes = kongruenz_contrat_statique::fautes(source);
    assert!(
        fautes.is_empty(),
        "types non fermés :\n  {}",
        fautes.join("\n  ")
    );
}

/// Le contrôle statique, testé lui-même : il sait rougir.
#[test]
fn le_controle_statique_sait_rougir() {
    let ouvert = "#[derive(Deserialize)]\npub struct A {\n    pub x: u8,\n}\n";
    let libre = "#[derive(Deserialize)]\n#[serde(deny_unknown_fields)]\npub struct B {\n    pub nom: String,\n}\n";
    let contraint =
        "#[derive(Deserialize)]\n#[serde(try_from = \"String\")]\npub struct C(String);\n";
    assert_eq!(kongruenz_contrat_statique::fautes(ouvert).len(), 1);
    assert_eq!(kongruenz_contrat_statique::fautes(libre).len(), 1);
    assert!(kongruenz_contrat_statique::fautes(contraint).is_empty());
}

mod kongruenz_contrat_statique {
    /// Fautes d'un source : struct désérialisable sans `deny_unknown_fields` (sauf newtype
    /// `try_from`), ou champ `String` / `Value` hors d'un newtype `try_from`.
    pub fn fautes(source: &str) -> Vec<String> {
        let lignes: Vec<&str> = source.lines().collect();
        let mut fautes = Vec::new();
        let mut i = 0;
        while i < lignes.len() {
            let l = lignes[i].trim();
            if l.starts_with("#[derive(") && l.contains("Deserialize") {
                let mut attrs = String::new();
                let mut j = i;
                while j < lignes.len() && !lignes[j].trim_start().starts_with("pub ") {
                    attrs.push_str(lignes[j]);
                    j += 1;
                }
                let Some(decl) = lignes.get(j).map(|s| s.trim()) else {
                    break;
                };
                let contraint = attrs.contains("try_from");
                if decl.starts_with("pub struct") {
                    let nom = decl.split_whitespace().nth(2).unwrap_or("?");
                    if !contraint && !attrs.contains("deny_unknown_fields") {
                        fautes.push(format!("{nom} : sans deny_unknown_fields"));
                    }
                    if !contraint {
                        let mut k = j;
                        loop {
                            let c = lignes[k];
                            if c.contains(": String")
                                || c.contains("(String)")
                                || c.contains("Value")
                            {
                                fautes.push(format!("{nom} : champ texte libre « {} »", c.trim()));
                            }
                            if c.trim() == "}" || c.trim_end().ends_with(';') {
                                break;
                            }
                            k += 1;
                        }
                    }
                }
                i = j;
            }
            i += 1;
        }
        fautes
    }
}
