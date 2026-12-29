//! Story E3.2, domaine : constater le résultat et clore, sans calcul (FR-E12, FR-E13 ; I-1, I-3, I-9, I-11,
//! I-12 ; table des refus R-4, R-8, R-10, R-13, R-20). Données fictives : personnes en identifiants
//! opaques, UUID fixes.
//!
//! Un test qui parcourt des cas les juge **tous** avant d'échouer ([`Cas`]) : aucun cas n'en cache
//! un autre. Un flux qui ne se replie pas est un cas faux, pas un arrêt ([`sur`]).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

use std::fmt::Debug;

use entite_domain::{
    AdministrateurInitial, Constat, Constitution, Decision, DecisionId, DecisionOrgane, Entite,
    EntiteId, ErreurDomaine, ErreurRepli, EtatDecision, FaitEntite, Forme, MandatId, Objet,
    OrganeId, Pays, Proposition, QualiteId, ResultatDecision, Titre, TypeForme, TypeOrgane,
    ValeurVoix,
};
use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use uuid::Uuid;

use ResultatDecision::{Adoptee, Rejetee, SansSuite};
use ValeurVoix::{Abstention, Contre, Pour};

const RESULTATS: [ResultatDecision; 3] = [Adoptee, Rejetee, SansSuite];

const ASBL_BELGE: Forme = Forme {
    pays: Pays::Be,
    type_forme: TypeForme::Asbl,
};

/// Les cas d'un test, tous jugés avant d'échouer une seule fois, à la fin.
#[derive(Default)]
struct Cas {
    juges: usize,
    faux: Vec<String>,
}

impl Cas {
    fn juger<T: Debug + PartialEq>(&mut self, nom: &str, obtenu: &T, attendu: &T) {
        self.juges += 1;
        if obtenu != attendu {
            self.faux
                .push(format!("- {nom} : {obtenu:?}, attendu {attendu:?}"));
        }
    }

    /// Échoue en nommant chacun des cas faux.
    fn fin(self) {
        assert!(self.juges > 0, "aucun cas jugé");
        assert!(
            self.faux.is_empty(),
            "{} cas faux sur {} :\n{}",
            self.faux.len(),
            self.juges,
            self.faux.join("\n")
        );
    }
}

/// Juge tous les cas (nom, obtenu, attendu).
fn tous_les_cas<T: Debug + PartialEq>(liste: &[(String, T, T)]) {
    let mut cas = Cas::default();
    for (nom, obtenu, attendu) in liste {
        cas.juger(nom, obtenu, attendu);
    }
    cas.fin();
}

fn personne(n: u32) -> ActeurId {
    ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap()
}

const fn e() -> EntiteId {
    EntiteId::from_uuid(Uuid::from_u128(0x100))
}

const fn assemblee() -> OrganeId {
    OrganeId::from_uuid(Uuid::from_u128(0x102))
}

const fn administration() -> OrganeId {
    OrganeId::from_uuid(Uuid::from_u128(0x103))
}

fn qualite(n: u32) -> QualiteId {
    QualiteId::from_uuid(Uuid::from_u128(0x200 + u128::from(n)))
}

fn mandat(n: u32) -> MandatId {
    MandatId::from_uuid(Uuid::from_u128(0x300 + u128::from(n)))
}

fn decision(n: u32) -> DecisionId {
    DecisionId::from_uuid(Uuid::from_u128(0x400 + u128::from(n)))
}

/// La qualité de membre de la personne `n`.
fn q(n: u32) -> Titre {
    Titre::QualiteDeMembre(qualite(n))
}

/// Le mandat d'administrateur de la personne `n`.
fn m(n: u32) -> Titre {
    Titre::Mandat(mandat(n))
}

fn consentie(n: u32) -> FaitEntite {
    FaitEntite::ConstitutionConsentie {
        entite_id: e(),
        fondateur: personne(n),
    }
}

/// 1, 2 et 3 membres, 1 et 2 administrateurs, tous consentants : l'entité est constituée à la version 4.
/// 3 n'a voix qu'à l'assemblée générale, 9 n'est rien. `organe_designe` : l'organe désigné.
fn constitution(organe_designe: TypeOrgane) -> Vec<FaitEntite> {
    let proposee = FaitEntite::ConstitutionProposee {
        entite_id: e(),
        constitution: Constitution {
            forme: ASBL_BELGE,
            plafond: Niveau(3),
            fondateurs: [1, 2, 3].map(personne).to_vec(),
            assemblee_generale: assemblee(),
            organe_administration: administration(),
            organe_designe,
            qualites: [1, 2, 3].map(qualite).to_vec(),
            administrateurs_initiaux: [1, 2]
                .map(|n| AdministrateurInitial {
                    personne: personne(n),
                    mandat_id: mandat(n),
                })
                .to_vec(),
        },
    };
    vec![proposee, consentie(1), consentie(2), consentie(3)]
}

/// La décision `n`, d'objet `reference`, soumise à `organe_id` sous `titre`.
fn proposition(n: u32, organe_id: OrganeId, titre: Titre) -> Proposition {
    Proposition {
        decision_id: decision(n),
        organe_id,
        titre,
        objet: Objet::Reference,
        corrige: None,
    }
}

const fn soumise(proposition: Proposition) -> FaitEntite {
    FaitEntite::DecisionProposee {
        entite_id: e(),
        proposition,
    }
}

fn voix(n: u32, titre: Titre, valeur: ValeurVoix) -> FaitEntite {
    FaitEntite::VoixExprimee {
        entite_id: e(),
        decision_id: decision(n),
        titre,
        valeur,
    }
}

fn constat(n: u32, titre: Titre, resultat: ResultatDecision) -> FaitEntite {
    FaitEntite::ResultatConstate {
        entite_id: e(),
        decision_id: decision(n),
        titre,
        resultat,
    }
}

/// Une entité constituée et deux décisions : 1 à l'assemblée générale (version 5), 2 à l'administration
/// (version 6).
fn deux_decisions() -> Vec<FaitEntite> {
    let mut faits = constitution(TypeOrgane::OrganeAdministration);
    faits.push(soumise(proposition(1, assemblee(), q(1))));
    faits.push(soumise(proposition(2, administration(), m(1))));
    faits
}

/// `faits`, puis `suite`.
fn puis(faits: &[FaitEntite], suite: &[FaitEntite]) -> Vec<FaitEntite> {
    [faits, suite].concat()
}

/// Les deux décisions closes par 1 : 1 `adoptee` (version 7), 2 `rejetee` (version 8).
fn deux_closes() -> Vec<FaitEntite> {
    let clore = [constat(1, q(1), Adoptee), constat(2, m(1), Rejetee)];
    puis(&deux_decisions(), &clore)
}

/// Ce que rend `f` sur l'entité que portent `faits` ; l'erreur du repli s'ils ne se replient pas.
fn sur<T>(faits: &[FaitEntite], f: impl FnOnce(&Entite) -> T) -> Result<T, ErreurRepli> {
    Entite::replier(e(), faits).map(|x| f(&x.expect("l'entité existe")))
}

/// L'état de chaque décision, dans l'ordre.
fn etats(x: &Entite) -> Vec<EtatDecision> {
    x.decisions().iter().map(|d| d.etat).collect()
}

const fn close(resultat: ResultatDecision, titre: Titre, version: u64) -> EtatDecision {
    EtatDecision::Close(Constat {
        resultat,
        titre,
        constate_en: Version(version),
    })
}

/// La personne `n` constate `resultat` sur la décision `d`, sous `titre`.
fn constater(
    x: &Entite,
    n: u32,
    d: DecisionId,
    titre: Titre,
    resultat: ResultatDecision,
) -> Result<FaitEntite, ErreurDomaine> {
    Entite::constater_resultat(Some(x), &personne(n), Personne, d, titre, resultat)
}

/// La personne `n` vote `valeur` sur la décision `d`, sous `titre`.
fn voter(
    x: &Entite,
    n: u32,
    d: DecisionId,
    titre: Titre,
    valeur: ValeurVoix,
) -> Result<Decision<FaitEntite>, ErreurDomaine> {
    Entite::voter(Some(x), &personne(n), Personne, d, titre, valeur)
}

// @happy — FR-E12, premier critère : deux voix pour, 1 constate `adoptee` sous sa qualité. Le fait porte le
// résultat et le titre.
#[test]
fn deux_voix_pour_constat_adoptee() {
    let faits = puis(
        &deux_decisions(),
        &[voix(1, q(1), Pour), voix(1, q(2), Pour)],
    );
    assert_eq!(
        sur(&faits, |x| constater(x, 1, decision(1), q(1), Adoptee)),
        Ok(Ok(constat(1, q(1), Adoptee)))
    );
}

// @happy — FR-E12, I-11, I-12 : le constat relu clôt sa décision et elle seule. Le résultat, le titre et la
// version se lisent à côté des voix, qui ne changent pas ; l'autre décision reste proposée.
#[test]
fn decision_close_relue_a_cote_de_ses_voix() {
    let avant = puis(
        &deux_decisions(),
        &[voix(1, q(1), Pour), voix(1, q(2), Pour)],
    );
    let apres = puis(&avant, &[constat(1, q(3), Adoptee)]);
    let voix_lues = |x: &Entite| x.decisions()[0].voix.clone();
    let mut cas = Cas::default();
    cas.juger("version", &sur(&apres, Entite::version), &Ok(Version(9)));
    cas.juger(
        "états",
        &sur(&apres, etats),
        &Ok(vec![close(Adoptee, q(3), 9), EtatDecision::Proposee]),
    );
    cas.juger("voix", &sur(&apres, voix_lues), &sur(&avant, voix_lues));
    cas.fin();
}

// @happy @edge — FR-E12 : chacun des trois résultats se constate dans l'un et l'autre organe, par qui a
// proposé ou non, a voté ou non : seul le titre compte. Il se relit tel quel.
#[test]
fn les_trois_resultats_dans_les_deux_organes() {
    let base = puis(
        &deux_decisions(),
        &[voix(1, q(1), Pour), voix(2, m(1), Contre)],
    );
    let mut cas = Cas::default();
    for resultat in RESULTATS {
        for (d, n, titre) in [(1, 1, q(1)), (1, 3, q(3)), (2, 1, m(1)), (2, 2, m(2))] {
            let nom = format!("{resultat:?} sur {d} par {n}");
            let attendu = constat(d, titre, resultat);
            cas.juger(
                &format!("constater {nom}"),
                &sur(&base, |x| constater(x, n, decision(d), titre, resultat)),
                &Ok(Ok(attendu.clone())),
            );
            let mut attendus = vec![EtatDecision::Proposee; 2];
            attendus[d as usize - 1] = close(resultat, titre, 9);
            cas.juger(
                &format!("relire {nom}"),
                &sur(&puis(&base, &[attendu]), etats),
                &Ok(attendus),
            );
        }
    }
    cas.fin();
}

/// Des voix exprimées à l'administration, dont 1 et 2 sont les deux titulaires.
fn suffrages() -> Vec<(&'static str, Vec<FaitEntite>)> {
    let (v1, v2) = (|v| voix(2, m(1), v), |v| voix(2, m(2), v));
    vec![
        ("aucune voix", vec![]),
        ("une voix pour sur deux", vec![v1(Pour)]),
        ("une voix contre sur deux", vec![v1(Contre)]),
        ("une abstention sur deux", vec![v1(Abstention)]),
        ("deux voix pour", vec![v1(Pour), v2(Pour)]),
        ("partage", vec![v1(Pour), v2(Contre)]),
        ("deux voix contre", vec![v1(Contre), v2(Contre)]),
        ("deux abstentions", vec![v1(Abstention), v2(Abstention)]),
    ]
}

// @happy @edge — FR-E13, I-12, NFR-E09, Q5 : le résultat n'est jamais comparé aux voix. Ni quorum ni majorité
// (asbl-quorum, asbl-majorites non codées) : chacun des trois résultats est accepté quelles que soient les
// voix, même aucune, même toutes contraires ; un partage se clôt `sans_suite`, ou autrement.
#[test]
fn fr_e13_le_resultat_n_est_jamais_compare_aux_voix() {
    let mut cas = Vec::new();
    for (nom, exprimees) in suffrages() {
        let faits = puis(&deux_decisions(), &exprimees);
        for resultat in RESULTATS {
            cas.push((
                format!("{nom}, {resultat:?}"),
                sur(&faits, |x| constater(x, 2, decision(2), m(2), resultat)),
                Ok(Ok(constat(2, m(2), resultat))),
            ));
        }
    }
    tous_les_cas(&cas);
}

// @edge — FR-E13, FR-E03, I-6, I-12 : sans constat, une décision reste `proposee`, quels que soient l'organe
// désigné et ce qui suit : toutes les voix pour, d'autres décisions, le constat d'une autre.
#[test]
fn fr_e13_sans_constat_la_decision_reste_proposee() {
    let mut cas = Vec::new();
    for designe in [
        TypeOrgane::AssembleeGenerale,
        TypeOrgane::OrganeAdministration,
    ] {
        let mut faits = constitution(designe);
        faits.push(soumise(proposition(1, assemblee(), q(1))));
        for (nom, suite) in [
            ("elle seule", vec![]),
            (
                "toutes les voix",
                [1, 2, 3].map(|n| voix(1, q(n), Pour)).to_vec(),
            ),
            (
                "une autre, close",
                vec![
                    soumise(proposition(2, administration(), m(1))),
                    constat(2, m(1), Adoptee),
                ],
            ),
            (
                "une correction, close",
                vec![
                    soumise(Proposition {
                        corrige: Some(decision(1)),
                        ..proposition(3, assemblee(), q(1))
                    }),
                    constat(3, q(1), Adoptee),
                ],
            ),
        ] {
            faits.extend(suite);
            cas.push((
                format!("{designe:?} désigné, après {nom}"),
                sur(&faits, |x| x.decisions()[0].etat),
                Ok(EtatDecision::Proposee),
            ));
        }
    }
    tous_les_cas(&cas);
}

// @edge — I-13 : constater n'exécute rien. Une décision `adoptee`, d'objet admettre, retirer, ouvrir, clore ou
// durcir, ne touche ni les qualités, ni les mandats, ni la forme, ni le plafond.
#[test]
fn constater_adoptee_n_execute_rien() {
    let objets = [
        Objet::AdmettreMembre {
            personne: personne(9),
            qualite_id: qualite(9),
        },
        Objet::RetirerMembre {
            qualite_id: qualite(2),
        },
        Objet::OuvrirMandat {
            organe_id: administration(),
            personne: personne(3),
            mandat_id: mandat(3),
        },
        Objet::CloreMandat {
            mandat_id: mandat(2),
        },
        Objet::ReecrireForme { forme: ASBL_BELGE },
        Objet::DurcirPlafond {
            organe_id: administration(),
            plafond: Niveau(2),
        },
        Objet::Reference,
    ];
    let structure = |x: &Entite| {
        (
            x.qualites().to_vec(),
            x.mandats().to_vec(),
            x.forme(),
            x.plafond(),
        )
    };
    let depart = constitution(TypeOrgane::OrganeAdministration);
    let cas: Vec<_> = objets
        .into_iter()
        .map(|objet| {
            let nom = format!("{objet:?}");
            let p = Proposition {
                objet,
                ..proposition(1, assemblee(), q(1))
            };
            let faits = puis(&depart, &[soumise(p), constat(1, q(1), Adoptee)]);
            (nom, sur(&faits, structure), sur(&depart, structure))
        })
        .collect();
    tous_les_cas(&cas);
}

// @edge — I-11, FR-E12, quatrième critère : une correction est une nouvelle décision, dont `corrige` cite la
// première, close. Elle se propose, se vote et se clôt à son tour, sur un autre résultat ; la première reste
// inchangée à chaque pas.
#[test]
fn i11_corriger_une_decision_close_ne_la_change_pas() {
    let closes = deux_closes();
    let premieres = [
        (assemblee(), close(Adoptee, q(1), 7)),
        (administration(), close(Rejetee, m(1), 8)),
    ];
    let mut cas = Cas::default();
    for (n, (organe_id, etat)) in (1..).zip(premieres) {
        let premiere = DecisionOrgane {
            decision_id: decision(n),
            organe_id,
            objet: Objet::Reference,
            corrige: None,
            etat,
            voix: vec![],
        };
        let p = Proposition {
            corrige: Some(decision(n)),
            ..proposition(3, assemblee(), q(2))
        };
        cas.juger(
            &format!("proposer la correction de {n}"),
            &sur(&closes, |x| {
                Entite::proposer_decision(Some(x), &personne(2), Personne, &p)
            }),
            &Ok(Ok(soumise(p.clone()))),
        );
        let mut faits = closes.clone();
        for suite in [
            soumise(p),
            voix(3, q(3), Contre),
            constat(3, q(3), SansSuite),
        ] {
            let nom = format!("{n} inchangée après {suite:?}");
            faits.push(suite);
            let lue = sur(&faits, |x| x.decisions()[n as usize - 1].clone());
            cas.juger(&nom, &lue, &Ok(premiere.clone()));
        }
        cas.juger(
            &format!("la correction de {n} se clôt"),
            &sur(&faits, |x| x.decisions()[2].etat),
            &Ok(close(SansSuite, q(3), 11)),
        );
    }
    cas.fin();
}

// @edge — I-11 : clore une décision n'arrête pas les autres. Après la clôture de 1, on vote et on constate
// encore sur 2, et l'on propose une nouvelle décision ; l'identifiant de 1 reste pris (R-14).
#[test]
fn clore_une_decision_n_arrete_pas_les_autres() {
    let faits = puis(&deux_decisions(), &[constat(1, q(1), Adoptee)]);
    let proposer = |n| {
        sur(&faits, |x| {
            let p = proposition(n, assemblee(), q(1));
            Entite::proposer_decision(Some(x), &personne(1), Personne, &p)
        })
    };
    let mut cas = Cas::default();
    cas.juger(
        "constater 2",
        &sur(&faits, |x| constater(x, 2, decision(2), m(2), Rejetee)),
        &Ok(Ok(constat(2, m(2), Rejetee))),
    );
    cas.juger(
        "voter sur 2",
        &sur(&faits, |x| voter(x, 2, decision(2), m(2), Contre)),
        &Ok(Ok(Decision::Fait(voix(2, m(2), Contre)))),
    );
    cas.juger(
        "proposer 3",
        &proposer(3),
        &Ok(Ok(soumise(proposition(3, assemblee(), q(1))))),
    );
    cas.juger(
        "reprendre l'identifiant de 1",
        &proposer(1),
        &Ok(Err(ErreurDomaine::ObjetExistant)),
    );
    cas.fin();
}

// @negative @security — R-20, I-11, SEC-016 : une décision close n'accepte plus aucune voix, dans aucun
// organe : ni une première, ni une autre valeur, ni la même renvoyée, qui avant la clôture était sans effet.
#[test]
fn sec_016_aucune_voix_apres_la_cloture() {
    let base = puis(
        &deux_decisions(),
        &[voix(1, q(1), Pour), voix(2, m(1), Pour)],
    );
    let closes = puis(
        &base,
        &[constat(1, q(1), Adoptee), constat(2, m(1), Adoptee)],
    );
    let mut cas = Vec::new();
    for (d, n, titre) in [(1, 1, q(1)), (1, 2, q(2)), (2, 1, m(1)), (2, 2, m(2))] {
        for valeur in [Pour, Contre, Abstention] {
            cas.push((
                format!("{n} vote {valeur:?} sur {d}"),
                sur(&closes, |x| voter(x, n, decision(d), titre, valeur)),
                Ok(Err(ErreurDomaine::ObjetClos)),
            ));
        }
    }
    tous_les_cas(&cas);
}

// @negative @security — R-20, I-11, SEC-016 : le résultat constaté ne se modifie pas. Tout second constat est
// refusé, même identique, même de la même personne ; il n'est pas « sans effet ».
#[test]
fn sec_016_second_constat_refuse() {
    let closes = deux_closes();
    let mut cas = Vec::new();
    for (d, n, titre) in [(1, 1, q(1)), (1, 2, q(2)), (2, 1, m(1)), (2, 2, m(2))] {
        for resultat in RESULTATS {
            cas.push((
                format!("{n} constate {resultat:?} sur {d}"),
                sur(&closes, |x| constater(x, n, decision(d), titre, resultat)),
                Ok(Err(ErreurDomaine::ObjetClos)),
            ));
        }
    }
    tous_les_cas(&cas);
}

// @negative — R-13, R-8 : sous un titre valable, une décision que l'entité ne connaît pas ; l'identifiant
// d'un objet d'un autre genre ne la fait pas connaître. Une entité inconnue.
#[test]
fn r13_r8_decision_ou_entite_inconnue() {
    let faits = deux_decisions();
    let mut cas: Vec<_> = [
        ("aucun objet", Uuid::from_u128(0x999)),
        ("un organe", *assemblee().as_uuid()),
        ("sa qualité", *qualite(1).as_uuid()),
    ]
    .into_iter()
    .map(|(nom, id)| {
        let d = DecisionId::from_uuid(id);
        (
            format!("décision qui désigne {nom}"),
            sur(&faits, |x| constater(x, 1, d, q(1), Adoptee)),
            Ok(Err(ErreurDomaine::ObjetInconnu)),
        )
    })
    .collect();
    cas.push((
        "entité inconnue".to_owned(),
        Ok(Entite::constater_resultat(
            None,
            &personne(1),
            Personne,
            decision(1),
            q(1),
            Adoptee,
        )),
        Ok(Err(ErreurDomaine::ObjetInconnu)),
    ));
    tous_les_cas(&cas);
}

/// Des titres qui ne donnent pas voix à la personne `n` dans l'organe de la décision `d`. 2 a voix dans les
/// deux organes, 3 à l'assemblée générale seulement, 9 dans aucun.
fn titres_sans_voix() -> Vec<(&'static str, u32, u32, Titre)> {
    let faux_mandat = Titre::Mandat(MandatId::from_uuid(*qualite(2).as_uuid()));
    let fausse_qualite = Titre::QualiteDeMembre(QualiteId::from_uuid(*mandat(2).as_uuid()));
    vec![
        ("titre inventé", 1, 9, q(9)),
        ("mandat inventé", 2, 3, m(3)),
        ("qualité d'autrui, sans titre", 1, 9, q(1)),
        ("mandat d'autrui, sans titre", 2, 9, m(1)),
        ("qualité d'autrui", 1, 2, q(1)),
        ("mandat d'autrui", 2, 2, m(1)),
        ("mandat d'autrui, membre", 2, 3, m(1)),
        ("sa qualité à l'administration", 2, 2, q(2)),
        ("sa qualité, sans mandat", 2, 3, q(3)),
        ("son mandat à l'assemblée", 1, 2, m(2)),
        ("sa qualité citée comme mandat", 1, 2, faux_mandat),
        ("sa qualité citée comme mandat", 2, 2, faux_mandat),
        ("son mandat cité comme qualité", 1, 2, fausse_qualite),
        ("son mandat cité comme qualité", 2, 2, fausse_qualite),
    ]
}

// @negative @security — R-10, I-9, SEC-015, C-4 : constater sans titre dans l'organe, sous le titre d'autrui, ou
// sous son titre d'un autre organe ou d'un autre genre.
#[test]
fn sec_015_constater_sans_titre_dans_l_organe_refuse() {
    let faits = deux_decisions();
    let cas: Vec<_> = titres_sans_voix()
        .into_iter()
        .map(|(nom, d, n, titre)| {
            (
                format!("{nom}, décision {d}"),
                sur(&faits, |x| constater(x, n, decision(d), titre, Adoptee)),
                Ok(Err(ErreurDomaine::SansTitre)),
            )
        })
        .collect();
    tous_les_cas(&cas);
}

// @security — SEC-015, décisions du PO du 2026-12-29 (le titre se juge avant tout autre défaut) : sur une
// décision close, qui n'a pas voix dans l'organe reçoit `SansTitre`, en constatant comme en votant. Le refus ne
// dit ni que la décision est close, ni sur quel résultat.
#[test]
fn sec_015_sans_titre_la_cloture_ne_se_voit_pas() {
    let closes = deux_closes();
    let mut cas = Vec::new();
    for (nom, d, n, titre) in titres_sans_voix() {
        for resultat in RESULTATS {
            cas.push((
                format!("constater {resultat:?}, {nom}, décision {d}"),
                sur(&closes, |x| {
                    constater(x, n, decision(d), titre, resultat).err()
                }),
                Ok(Some(ErreurDomaine::SansTitre)),
            ));
        }
        cas.push((
            format!("voter, {nom}, décision {d}"),
            sur(&closes, |x| voter(x, n, decision(d), titre, Pour).err()),
            Ok(Some(ErreurDomaine::SansTitre)),
        ));
    }
    tous_les_cas(&cas);
}

// @security — SEC-015, R-13, décisions du PO du 2026-12-29 : sur une décision inconnue, `SansTitre` encore, sous
// un titre inventé ou celui d'autrui. Sous un titre à soi, fût-il d'un autre organe, on apprend qu'elle est
// inconnue : une décision inconnue n'a pas d'organe (même réponse que pour voter).
#[test]
fn sec_015_sans_titre_la_decision_inconnue_ne_se_voit_pas() {
    let faits = deux_decisions();
    let inconnue = decision(9);
    let mut cas = Vec::new();
    for (n, titre, attendu) in [
        (9, q(9), ErreurDomaine::SansTitre),
        (9, q(1), ErreurDomaine::SansTitre),
        (9, m(1), ErreurDomaine::SansTitre),
        (2, q(1), ErreurDomaine::SansTitre),
        (2, m(1), ErreurDomaine::SansTitre),
        (3, m(3), ErreurDomaine::SansTitre),
        (2, q(2), ErreurDomaine::ObjetInconnu),
        (2, m(2), ErreurDomaine::ObjetInconnu),
        (3, q(3), ErreurDomaine::ObjetInconnu),
    ] {
        cas.push((
            format!("{n} sous {titre:?}"),
            sur(&faits, |x| constater(x, n, inconnue, titre, Adoptee)),
            Ok(Err(attendu)),
        ));
    }
    tous_les_cas(&cas);
}

// @negative @security — I-3, R-10, SEC-015, décision du PO du 2026-12-29 : en constitution, aucun titre n'est
// ouvert. Constater y reçoit `SansTitre`, sous la qualité ou le mandat annoncés, que l'acteur ait consenti (1),
// pas encore (3), ou ne soit pas cité (9).
#[test]
fn i3_entite_en_constitution_aucun_constat() {
    let faits = &constitution(TypeOrgane::OrganeAdministration)[..3];
    let mut cas = Vec::new();
    for n in [1, 3, 9] {
        for titre in [q(1), m(1), q(n), m(n)] {
            cas.push((
                format!("{n} sous {titre:?}"),
                sur(faits, |x| constater(x, n, decision(1), titre, Adoptee)),
                Ok(Err(ErreurDomaine::SansTitre)),
            ));
        }
    }
    tous_les_cas(&cas);
}

// @security — SEC-014, SEC-010, I-1, NFR-E01, R-4 (garde de second rang) : ni un agent ni un service ne
// constate, dans aucune situation, fût-ce sous l'identifiant et le titre d'un membre. Une personne le peut.
#[test]
fn sec_014_ni_agent_ni_service_ne_constate() {
    let depart = constitution(TypeOrgane::OrganeAdministration);
    let par = |x: Option<&Entite>, nature| {
        Entite::constater_resultat(x, &personne(1), nature, decision(1), q(1), Adoptee)
    };
    let mut cas = Vec::new();
    for nature in [Agent, Service] {
        cas.push((
            format!("{nature:?}, entité absente"),
            Ok(par(None, nature)),
            Ok(Err(ErreurDomaine::NatureNonAdmise)),
        ));
        for (nom, faits) in [
            ("en constitution", depart[..1].to_vec()),
            ("décision proposée", deux_decisions()),
            ("décision close", deux_closes()),
        ] {
            cas.push((
                format!("{nature:?}, {nom}"),
                sur(&faits, |x| par(Some(x), nature)),
                Ok(Err(ErreurDomaine::NatureNonAdmise)),
            ));
        }
    }
    cas.push((
        "une personne".to_owned(),
        sur(&deux_decisions(), |x| par(Some(x), Personne)),
        Ok(Ok(constat(1, q(1), Adoptee))),
    ));
    tous_les_cas(&cas);
}

// @negative — une suite que les actes n'écrivent jamais ne se replie pas : constat sans entité, avant la
// constitution, sur une décision inconnue, second constat même identique, voix après la clôture. I-2 : le
// constat d'une autre entité.
#[test]
fn suite_invalide_refusee_au_repli() {
    use ErreurRepli::{AutreEntite, PremierFaitAttendu, TransitionInvalide};
    let c = || constat(1, q(1), Adoptee);
    let depart = constitution(TypeOrgane::OrganeAdministration);
    let close = puis(&deux_decisions(), &[c()]);
    let etranger = FaitEntite::ResultatConstate {
        entite_id: EntiteId::from_uuid(Uuid::from_u128(0x999)),
        decision_id: decision(1),
        titre: q(1),
        resultat: Adoptee,
    };
    let cas = [
        ("sans entité", vec![c()], PremierFaitAttendu),
        (
            "en constitution",
            puis(&depart[..1], &[c()]),
            TransitionInvalide,
        ),
        (
            "décision inconnue",
            puis(&depart, &[c()]),
            TransitionInvalide,
        ),
        (
            "second constat, identique",
            puis(&close, &[c()]),
            TransitionInvalide,
        ),
        (
            "second constat, autre résultat",
            puis(&close, &[constat(1, q(2), Rejetee)]),
            TransitionInvalide,
        ),
        (
            "voix après la clôture",
            puis(&close, &[voix(1, q(2), Pour)]),
            TransitionInvalide,
        ),
        (
            "autre entité",
            puis(&deux_decisions(), &[etranger]),
            AutreEntite,
        ),
    ]
    .map(|(nom, faits, attendu)| {
        (
            nom.to_owned(),
            Entite::replier(e(), &faits).map(|_| ()),
            Err(attendu),
        )
    });
    tous_les_cas(&cas);
}

/// Un exemple de chacun des sept objets.
fn sept_objets() -> [Objet; 7] {
    [
        Objet::AdmettreMembre {
            personne: personne(9),
            qualite_id: qualite(9),
        },
        Objet::RetirerMembre {
            qualite_id: qualite(2),
        },
        Objet::OuvrirMandat {
            organe_id: administration(),
            personne: personne(3),
            mandat_id: mandat(3),
        },
        Objet::CloreMandat {
            mandat_id: mandat(2),
        },
        Objet::ReecrireForme { forme: ASBL_BELGE },
        Objet::DurcirPlafond {
            organe_id: administration(),
            plafond: Niveau(2),
        },
        Objet::Reference,
    ]
}

// @edge — FR-E12, FR-E13, I-12 : constater ne juge pas l'objet. Chacun des sept objets se clôt sur chacun des
// trois résultats ; `adoptee` encore quand une autre décision, de même objet, est déjà adoptée : c'est
// l'enregistrement (E2.1) qui dira laquelle s'exécute.
#[test]
fn fr_e13_le_constat_ne_juge_pas_l_objet() {
    let mut cas = Vec::new();
    for objet in sept_objets() {
        let p = |n| {
            soumise(Proposition {
                objet: objet.clone(),
                ..proposition(n, assemblee(), q(1))
            })
        };
        let depart = constitution(TypeOrgane::OrganeAdministration);
        let seule = puis(&depart, &[p(1)]);
        let apres_une_autre = puis(&depart, &[p(1), p(2), constat(2, q(2), Adoptee)]);
        for resultat in RESULTATS {
            for (nom, faits) in [
                ("seule", &seule),
                ("une autre, de même objet, adoptée", &apres_une_autre),
            ] {
                cas.push((
                    format!("{objet:?}, {resultat:?}, {nom}"),
                    sur(faits, |x| constater(x, 1, decision(1), q(1), resultat)),
                    Ok(Ok(constat(1, q(1), resultat))),
                ));
            }
        }
    }
    tous_les_cas(&cas);
}

// @edge — I-11 : une correction ne bloque rien. La première, encore ouverte, se constate après avoir été
// corrigée ; la correction, avant la première. Une décision se corrige quel que soit son résultat.
#[test]
fn i11_une_correction_ne_bloque_aucun_constat() {
    let p = Proposition {
        corrige: Some(decision(1)),
        ..proposition(3, assemblee(), q(1))
    };
    let faits = puis(&deux_decisions(), &[soumise(p.clone())]);
    let correction_close = puis(&faits, &[constat(3, q(1), Rejetee)]);
    let mut cas: Vec<_> = [
        ("la première, corrigée", 1, &faits),
        ("la correction, la première ouverte", 3, &faits),
        ("la première, correction close", 1, &correction_close),
    ]
    .into_iter()
    .map(|(nom, d, faits)| {
        (
            nom.to_owned(),
            sur(faits, |x| constater(x, 2, decision(d), q(2), Adoptee)),
            Ok(Ok(constat(d, q(2), Adoptee))),
        )
    })
    .collect();
    for resultat in RESULTATS {
        let close = puis(&deux_decisions(), &[constat(1, q(1), resultat)]);
        cas.push((
            format!("corriger une décision {resultat:?}"),
            sur(&close, |x| {
                Entite::proposer_decision(Some(x), &personne(1), Personne, &p)
            }),
            Ok(Ok(soumise(p.clone()))),
        ));
    }
    tous_les_cas(&cas);
}
