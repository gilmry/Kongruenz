//! Configuration des adaptateurs réels, lue de l'environnement (story 4.5b, attente-4.5 E-1).
//!
//! Trois cas, jamais un quatrième :
//! - **aucune** variable des adaptateurs : le binaire branche les ports absents et refuse tout
//!   (développement sans service, test de démarrage) ;
//! - **toutes** les variables obligatoires : il branche la base, OpenBao et Keycloak ;
//! - **une partie** seulement : il refuse de démarrer et nomme ce qui manque. Une configuration
//!   partielle n'est jamais complétée par des ports absents ni par des valeurs de démonstration.
//!
//! Les valeurs ne paraissent dans aucun message : `Debug` masque l'adresse de la base (elle porte
//! un mot de passe) et le jeton d'OpenBao.

use std::time::Duration;

/// Variables obligatoires dès que l'une d'elles est posée.
pub const OBLIGATOIRES: [&str; 7] = [
    "KZ_BASE_URL",
    "KZ_BAO_ADRESSE",
    "KZ_BAO_JETON",
    "KZ_BAO_CLE",
    "KZ_KC_EMETTEUR",
    "KZ_KC_JWKS",
    "KZ_KC_AUDIENCES_DECONNEXION",
];

/// Ce qu'il faut pour brancher les adaptateurs réels.
#[derive(Clone, PartialEq, Eq)]
pub struct Configuration {
    /// Adresse de la base de l'OS, rôle applicatif (secret).
    pub base_url: String,
    /// Adresse d'OpenBao, montage transit, nom et préfixe de la clé de signature.
    pub bao_adresse: String,
    pub bao_montage: String,
    pub bao_cle: String,
    pub bao_prefixe: String,
    /// Jeton d'accès à OpenBao, borné à la signature (secret).
    pub bao_jeton: String,
    /// `iss` attendu des jetons : l'adresse du royaume telle que l'associé l'appelle.
    pub kc_emetteur: String,
    /// JWKS du royaume, lu par l'adresse interne de la grappe.
    pub kc_jwks: String,
    /// Audience des jetons d'accès.
    pub kc_audience: String,
    /// Clients de connexion dont une déconnexion est acceptée (A-14 : `aud` du `logout_token`).
    pub kc_audiences_deconnexion: Vec<String>,
    /// Durée de vie maximale d'un jeton d'accès, tolérance comprise : la rétention des
    /// déconnexions `[à confirmer : durée de vie des jetons du royaume]`.
    pub retention: Duration,
}

impl std::fmt::Debug for Configuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Configuration")
            .field("base_url", &"***")
            .field("bao_adresse", &self.bao_adresse)
            .field("bao_cle", &self.bao_cle)
            .field("bao_jeton", &"***")
            .field("kc_emetteur", &self.kc_emetteur)
            .field("kc_jwks", &self.kc_jwks)
            .finish_non_exhaustive()
    }
}

/// Une configuration incomplète ou hors forme : les **noms** fautifs, jamais les valeurs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incomplete(pub Vec<&'static str>);

impl std::fmt::Display for Incomplete {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "configuration incomplète ou hors forme : {}",
            self.0.join(", ")
        )
    }
}

/// Lit la configuration par `lire` (l'environnement, ou une table dans les tests).
///
/// # Errors
/// [`Incomplete`] si une partie seulement des variables obligatoires est posée, ou si une valeur
/// est vide ou hors forme.
pub fn lire(lire: impl Fn(&str) -> Option<String>) -> Result<Option<Configuration>, Incomplete> {
    let val = |n: &str| lire(n).filter(|v| !v.trim().is_empty());
    if OBLIGATOIRES.iter().all(|n| val(n).is_none()) {
        return Ok(None);
    }
    let mut fautes: Vec<&'static str> = OBLIGATOIRES
        .iter()
        .copied()
        .filter(|n| val(n).is_none())
        .collect();
    let retention = val("KZ_RETENTION_SECONDES").map_or(Some(Duration::from_secs(330)), |v| {
        v.parse::<u64>()
            .ok()
            .filter(|s| (60..=86_400).contains(s))
            .map(Duration::from_secs)
    });
    if retention.is_none() {
        fautes.push("KZ_RETENTION_SECONDES");
    }
    let audiences: Vec<String> = val("KZ_KC_AUDIENCES_DECONNEXION")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_owned)
        .collect();
    let url = |n: &'static str, fautes: &mut Vec<&'static str>| {
        let v = val(n).unwrap_or_default();
        if !(v.is_empty() || v.starts_with("http://") || v.starts_with("https://")) {
            fautes.push(n);
        }
        v
    };
    let bao_adresse = url("KZ_BAO_ADRESSE", &mut fautes);
    let kc_emetteur = url("KZ_KC_EMETTEUR", &mut fautes);
    let kc_jwks = url("KZ_KC_JWKS", &mut fautes);
    let base_url = val("KZ_BASE_URL").unwrap_or_default();
    if !base_url.is_empty() && !base_url.starts_with("postgres") {
        fautes.push("KZ_BASE_URL");
    }
    if !fautes.is_empty() {
        fautes.sort_unstable();
        fautes.dedup();
        return Err(Incomplete(fautes));
    }
    let bao_cle = val("KZ_BAO_CLE").unwrap_or_default();
    Ok(Some(Configuration {
        base_url,
        bao_adresse,
        bao_montage: val("KZ_BAO_MONTAGE").unwrap_or_else(|| "transit".to_owned()),
        bao_prefixe: val("KZ_BAO_PREFIXE").unwrap_or_else(|| bao_cle.clone()),
        bao_cle,
        bao_jeton: val("KZ_BAO_JETON").unwrap_or_default(),
        kc_emetteur,
        kc_jwks,
        kc_audience: val("KZ_KC_AUDIENCE").unwrap_or_else(|| "kongruenz".to_owned()),
        kc_audiences_deconnexion: audiences,
        retention: retention.unwrap_or(Duration::from_secs(330)),
    }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "cible de test")]
    use std::collections::HashMap;

    use super::*;

    fn complete() -> HashMap<&'static str, String> {
        [
            ("KZ_BASE_URL", "postgresql://app:fictif@base.invalid/k"),
            ("KZ_BAO_ADRESSE", "http://bao.invalid:8200"),
            ("KZ_BAO_JETON", "jeton-fictif"),
            ("KZ_BAO_CLE", "signature-audit"),
            ("KZ_KC_EMETTEUR", "http://127.0.0.1:30080/realms/essai"),
            (
                "KZ_KC_JWKS",
                "http://kc.invalid/realms/essai/protocol/openid-connect/certs",
            ),
            ("KZ_KC_AUDIENCES_DECONNEXION", "os-personne, autre"),
        ]
        .into_iter()
        .map(|(k, v)| (k, v.to_owned()))
        .collect()
    }

    fn depuis(t: &HashMap<&'static str, String>) -> Result<Option<Configuration>, Incomplete> {
        lire(|n| t.get(n).cloned())
    }

    // @happy — rien de posé : ports absents ; tout posé : configuration, valeurs par défaut.
    #[test]
    fn rien_ou_tout() {
        assert_eq!(depuis(&HashMap::new()), Ok(None));
        let c = depuis(&complete()).unwrap().unwrap();
        assert_eq!(c.bao_montage, "transit");
        assert_eq!(c.bao_prefixe, "signature-audit");
        assert_eq!(c.kc_audience, "kongruenz");
        assert_eq!(c.kc_audiences_deconnexion, ["os-personne", "autre"]);
        assert_eq!(c.retention, Duration::from_secs(330));
    }

    // @negative @security — une partie seulement, une valeur vide ou hors forme : refus, et les
    // noms seuls ; `Debug` ne montre ni la base ni le jeton.
    #[test]
    fn partielle_ou_hors_forme_refusee_sans_valeur() {
        for retiree in OBLIGATOIRES {
            let mut t = complete();
            t.remove(retiree);
            assert_eq!(depuis(&t), Err(Incomplete(vec![retiree])), "{retiree}");
        }
        let mut t = complete();
        t.insert("KZ_BAO_ADRESSE", "  ".to_owned());
        t.insert("KZ_KC_JWKS", "fichier:///etc".to_owned());
        t.insert("KZ_RETENTION_SECONDES", "1".to_owned());
        let e = depuis(&t).unwrap_err();
        assert_eq!(
            e.0,
            ["KZ_BAO_ADRESSE", "KZ_KC_JWKS", "KZ_RETENTION_SECONDES"]
        );
        let c = depuis(&complete()).unwrap().unwrap();
        let vu = format!("{c:?} {e}");
        assert!(
            !vu.contains("fictif@") && !vu.contains("jeton-fictif"),
            "{vu}"
        );
    }
}
