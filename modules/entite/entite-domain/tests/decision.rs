//! Story E3.1, domaine : proposer une décision et voter sous son titre (FR-E10, FR-E11 ; I-1, I-7 à
//! I-10 ; QP3, QP5 ; table des refus R-4, R-8, R-10, R-13 à R-15, R-17 à R-19, R-21). Données
//! fictives : personnes en identifiants opaques, UUID fixes.
//!
//! Chaque refus tient à une seule faute : la même demande sans elle est acceptée.
//! Les scénarios de bord prouvent aussi l'**absence** de règle de droit : ni compétence d'organe, ni
//! minimum de membres ou d'administrateurs.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

use entite_domain::{
    AdministrateurInitial, Constitution, Decision, DecisionId, DecisionOrgane, Entite, EntiteId,
    ErreurDomaine, ErreurRepli, EtatDecision, FaitEntite, Forme, MandatId, Objet, OrganeId, Pays,
    Proposition, QualiteId, Titre, TypeForme, TypeOrgane, ValeurVoix, Voix,
};
use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::enveloppe::NatureActeur::{self, Agent, Personne, Service};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use uuid::Uuid;

const ASBL_BELGE: Forme = Forme {
    pays: Pays::Be,
    type_forme: TypeForme::Asbl,
};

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

/// Un identifiant qu'aucun objet de l'entité ne porte.
const fn inconnu() -> Uuid {
    Uuid::from_u128(0x999)
}

/// La qualité de membre de la personne `n`.
fn q(n: u32) -> Titre {
    Titre::QualiteDeMembre(qualite(n))
}

/// Le mandat d'administrateur de la personne `n`.
fn m(n: u32) -> Titre {
    Titre::Mandat(mandat(n))
}

/// La constitution des tests : les fondateurs `fondateurs`, tous membres ; `administrateurs`
/// administrateurs.
fn proposee_par(fondateurs: &[u32], administrateurs: &[u32]) -> FaitEntite {
    FaitEntite::ConstitutionProposee {
        entite_id: e(),
        constitution: Constitution {
            forme: ASBL_BELGE,
            plafond: Niveau(3),
            fondateurs: fondateurs.iter().map(|n| personne(*n)).collect(),
            assemblee_generale: assemblee(),
            organe_administration: administration(),
            organe_designe: TypeOrgane::OrganeAdministration,
            qualites: fondateurs.iter().map(|n| qualite(*n)).collect(),
            administrateurs_initiaux: administrateurs
                .iter()
                .map(|n| AdministrateurInitial {
                    personne: personne(*n),
                    mandat_id: mandat(*n),
                })
                .collect(),
        },
    }
}

/// 1, 2 et 3 membres, 1 et 2 administrateurs : 3 n'a voix qu'à l'assemblée générale, 9 n'est rien.
fn proposee() -> FaitEntite {
    proposee_par(&[1, 2, 3], &[1, 2])
}

fn consentie(n: u32) -> FaitEntite {
    FaitEntite::ConstitutionConsentie {
        entite_id: e(),
        fondateur: personne(n),
    }
}

/// Les quatre faits de la constitution : l'entité est constituée à la version 4.
fn constitution() -> Vec<FaitEntite> {
    vec![proposee(), consentie(1), consentie(2), consentie(3)]
}

fn repliee(faits: &[FaitEntite]) -> Entite {
    Entite::replier(e(), faits)
        .expect("les faits se replient")
        .expect("l'entité existe")
}

fn constituee() -> Entite {
    repliee(&constitution())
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

const fn fait(proposition: Proposition) -> FaitEntite {
    FaitEntite::DecisionProposee {
        entite_id: e(),
        proposition,
    }
}

const fn voix(decision_id: DecisionId, titre: Titre, valeur: ValeurVoix) -> FaitEntite {
    FaitEntite::VoixExprimee {
        entite_id: e(),
        decision_id,
        titre,
        valeur,
    }
}

/// La personne `n` propose `p` à l'entité `x`.
fn proposer(x: &Entite, n: u32, p: &Proposition) -> Result<FaitEntite, ErreurDomaine> {
    Entite::proposer_decision(Some(x), &personne(n), Personne, p)
}

/// La personne `n` propose `objet` à l'assemblée générale, sous sa propre qualité.
fn proposer_objet(x: &Entite, n: u32, objet: Objet) -> Result<FaitEntite, ErreurDomaine> {
    let p = Proposition {
        objet,
        ..proposition(50, assemblee(), q(n))
    };
    proposer(x, n, &p)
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

/// Une entité constituée et deux décisions : 1 à l'assemblée générale, 2 à l'administration.
fn faits_avec_decisions() -> Vec<FaitEntite> {
    let mut faits = constitution();
    faits.push(fait(proposition(1, assemblee(), q(1))));
    faits.push(fait(proposition(2, administration(), m(1))));
    faits
}

/// Un mandat pour 3, membre sans mandat, à l'organe `organe_id`.
fn mandat_de_3(organe_id: OrganeId) -> Objet {
    Objet::OuvrirMandat {
        organe_id,
        personne: personne(3),
        mandat_id: mandat(3),
    }
}

/// Un exemple exécutable de chacun des sept objets.
fn sept_objets() -> [Objet; 7] {
    [
        Objet::AdmettreMembre {
            personne: personne(9),
            qualite_id: qualite(9),
        },
        Objet::RetirerMembre {
            qualite_id: qualite(2),
        },
        mandat_de_3(administration()),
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

// @happy — FR-E10, premier critère : l'administrateur 1 propose sous son mandat une décision d'objet
// `reference` ; le fait porte l'organe et l'objet, la décision se relit `proposee`, sans voix.
#[test]
fn administrateur_propose_sous_son_mandat() {
    let p = proposition(1, administration(), m(1));
    assert_eq!(proposer(&constituee(), 1, &p), Ok(fait(p.clone())));
    let mut faits = constitution();
    faits.push(fait(p));
    let x = repliee(&faits);
    assert_eq!(x.version(), Version(5));
    assert_eq!(
        x.decisions(),
        [DecisionOrgane {
            decision_id: decision(1),
            organe_id: administration(),
            objet: Objet::Reference,
            corrige: None,
            etat: EtatDecision::Proposee,
            voix: Vec::new(),
        }]
    );
}

// @happy — FR-E10 : chacun des sept objets, exécutable dans l'état courant, est accepté dans l'un et
// l'autre organe, et se relit tel quel. La compétence de l'organe n'est pas jugée (I-13) ; proposer
// n'exécute rien : qualités, mandats, forme et plafond ne bougent pas.
#[test]
fn les_sept_objets_proposes_dans_les_deux_organes() {
    let x = constituee();
    for objet in sept_objets() {
        for (organe_id, titre) in [(assemblee(), q(1)), (administration(), m(1))] {
            let p = Proposition {
                objet: objet.clone(),
                ..proposition(1, organe_id, titre)
            };
            assert_eq!(proposer(&x, 1, &p), Ok(fait(p.clone())), "{p:?}");
            let mut faits = constitution();
            faits.push(fait(p));
            let apres = repliee(&faits);
            assert_eq!(apres.decisions().len(), 1);
            assert_eq!(apres.decisions()[0].objet, objet);
            assert_eq!(apres.decisions()[0].organe_id, organe_id);
            assert_eq!(apres.qualites(), x.qualites());
            assert_eq!(apres.mandats(), x.mandats());
            assert_eq!(apres.forme(), x.forme());
            assert_eq!(apres.plafond(), x.plafond());
        }
    }
}

// @happy — FR-E11 : à l'assemblée générale, 2 et 3 votent sous leur qualité, sans mandat (QP3) ; à
// l'administration, 1 et 2 sous leur mandat. Chaque voix porte la valeur, le titre et la version de
// son fait, sur la décision visée et nulle part ailleurs.
#[test]
fn deux_titulaires_votent_deux_voix_tracees() {
    let mut faits = faits_avec_decisions();
    for (n, d, titre, valeur) in [
        (2, 1, q(2), ValeurVoix::Pour),
        (3, 1, q(3), ValeurVoix::Contre),
        (1, 2, m(1), ValeurVoix::Abstention),
        (2, 2, m(2), ValeurVoix::Pour),
    ] {
        let v = voix(decision(d), titre, valeur);
        assert_eq!(
            voter(&repliee(&faits), n, decision(d), titre, valeur),
            Ok(Decision::Fait(v.clone()))
        );
        faits.push(v);
    }
    let x = repliee(&faits);
    assert_eq!(x.version(), Version(10));
    let lue = |titre, valeur, version| Voix {
        titre,
        valeur,
        exprimee_en: Version(version),
    };
    assert_eq!(
        x.decisions()[0].voix,
        [
            lue(q(2), ValeurVoix::Pour, 7),
            lue(q(3), ValeurVoix::Contre, 8)
        ]
    );
    assert_eq!(
        x.decisions()[1].voix,
        [
            lue(m(1), ValeurVoix::Abstention, 9),
            lue(m(2), ValeurVoix::Pour, 10)
        ]
    );
    // Aucune voix ne tranche : les deux décisions restent proposées (I-12).
    assert!(
        x.decisions()
            .iter()
            .all(|d| d.etat == EtatDecision::Proposee)
    );
}

// @edge — FR-E10 : deux propositions de même objet, identifiant à créer compris, coexistent, chacune
// le sien. Une proposition en cours ne réserve rien.
#[test]
fn deux_propositions_de_meme_objet_coexistent() {
    for objet in sept_objets() {
        let p = |n| Proposition {
            objet: objet.clone(),
            ..proposition(n, assemblee(), q(1))
        };
        let mut faits = constitution();
        faits.push(fait(p(1)));
        assert_eq!(
            proposer(&repliee(&faits), 1, &p(2)),
            Ok(fait(p(2))),
            "{objet:?}"
        );
        faits.push(fait(p(2)));
        let ids: Vec<_> = repliee(&faits)
            .decisions()
            .iter()
            .map(|d| d.decision_id)
            .collect();
        assert_eq!(ids, [decision(1), decision(2)]);
    }
}

// @edge — I-8 : un mandat se propose pour un membre qui n'en a aucun, et pour une personne qui n'est
// pas membre : un mandat ne dépend d'aucune qualité (PRD, glossaire).
#[test]
fn mandat_propose_pour_qui_n_en_a_aucun() {
    let x = constituee();
    for n in [3, 9] {
        let objet = Objet::OuvrirMandat {
            organe_id: administration(),
            personne: personne(n),
            mandat_id: mandat(n),
        };
        assert!(proposer_objet(&x, 1, objet).is_ok(), "{n}");
    }
}

// @edge — RP1 : aucun minimum n'est codé. Le seul membre, seul administrateur, propose son propre
// retrait et la clôture de son mandat.
#[test]
fn retrait_du_dernier_membre_et_du_dernier_mandat_proposables() {
    let x = repliee(&[proposee_par(&[1], &[1]), consentie(1)]);
    for objet in [
        Objet::RetirerMembre {
            qualite_id: qualite(1),
        },
        Objet::CloreMandat {
            mandat_id: mandat(1),
        },
    ] {
        assert!(proposer_objet(&x, 1, objet.clone()).is_ok(), "{objet:?}");
    }
}

// @edge — FR-E10 : `corrige` cite une décision de l'entité, du même organe ou de l'autre ; elle se
// relit, et la décision corrigée ne change pas.
#[test]
fn proposition_qui_corrige_une_decision_de_l_entite() {
    let mut faits = faits_avec_decisions();
    let avant = repliee(&faits);
    let correction = |n| Proposition {
        corrige: Some(decision(n)),
        ..proposition(3, assemblee(), q(2))
    };
    for n in [1, 2] {
        assert_eq!(
            proposer(&avant, 2, &correction(n)),
            Ok(fait(correction(n))),
            "{n}"
        );
    }
    faits.push(fait(correction(1)));
    let x = repliee(&faits);
    assert_eq!(x.decisions()[2].corrige, Some(decision(1)));
    assert_eq!(x.decisions()[..2], *avant.decisions());
}

// @edge — I-10, QP5 : la même valeur renvoyée sous le même titre est sans effet et rend la version de
// la première voix, même après d'autres faits.
#[test]
fn i10_meme_voix_renvoyee_sans_effet() {
    let mut faits = faits_avec_decisions();
    faits.push(voix(decision(1), q(2), ValeurVoix::Contre));
    faits.push(voix(decision(1), q(3), ValeurVoix::Pour));
    assert_eq!(
        voter(&repliee(&faits), 2, decision(1), q(2), ValeurVoix::Contre),
        Ok(Decision::SansEffet {
            version: Version(7)
        })
    );
}

// @edge — I-10 : une voix par titre **et** par décision. Une personne qui a déjà voté reste libre de
// sa voix sur une autre décision du même organe, et sous son autre titre dans l'autre organe.
#[test]
fn i10_une_voix_n_engage_que_sa_decision() {
    let mut faits = faits_avec_decisions();
    faits.push(fait(proposition(3, assemblee(), q(1))));
    faits.push(voix(decision(1), q(2), ValeurVoix::Pour));
    let x = repliee(&faits);
    for (d, titre) in [(3, q(2)), (2, m(2))] {
        assert_eq!(
            voter(&x, 2, decision(d), titre, ValeurVoix::Contre),
            Ok(Decision::Fait(voix(decision(d), titre, ValeurVoix::Contre))),
            "{d}"
        );
    }
}

// @negative — R-10, I-9 : sans titre dans l'organe, ni proposition ni voix. 3 est membre sans mandat ;
// 9 n'est rien. Chacun cite un titre qui n'existe pas.
#[test]
fn r10_sans_titre_dans_l_organe_refuse() {
    let x = repliee(&faits_avec_decisions());
    for (n, organe_id, d, titre) in [
        (3, administration(), 2, m(3)),
        (9, assemblee(), 1, q(9)),
        (9, administration(), 2, m(9)),
    ] {
        assert_eq!(
            proposer(&x, n, &proposition(3, organe_id, titre)),
            Err(ErreurDomaine::SansTitre),
            "proposer {n} {titre:?}"
        );
        assert_eq!(
            voter(&x, n, decision(d), titre, ValeurVoix::Pour),
            Err(ErreurDomaine::SansTitre),
            "voter {n} {titre:?}"
        );
    }
    // 3 a voix à l'assemblée générale : les refus tiennent à l'organe.
    assert!(proposer(&x, 3, &proposition(3, assemblee(), q(3))).is_ok());
    assert!(voter(&x, 3, decision(1), q(3), ValeurVoix::Pour).is_ok());
}

// @security — SEC-015, I-9 : proposer ou voter sous le titre d'une autre personne. L'acteur a
// lui-même voix dans l'organe : seul le titre cité n'est pas le sien.
#[test]
fn sec_015_titre_d_une_autre_personne_refuse() {
    let x = repliee(&faits_avec_decisions());
    for (organe_id, d, autrui, sien) in [
        (assemblee(), 1, q(1), q(2)),
        (administration(), 2, m(1), m(2)),
    ] {
        assert_eq!(
            proposer(&x, 2, &proposition(3, organe_id, autrui)),
            Err(ErreurDomaine::SansTitre),
            "proposer sous {autrui:?}"
        );
        assert_eq!(
            voter(&x, 2, decision(d), autrui, ValeurVoix::Pour),
            Err(ErreurDomaine::SansTitre),
            "voter sous {autrui:?}"
        );
        assert!(proposer(&x, 2, &proposition(3, organe_id, sien)).is_ok());
        assert!(voter(&x, 2, decision(d), sien, ValeurVoix::Pour).is_ok());
    }
}

// @security — SEC-015, QP3, R-10 : proposer ou voter sous son propre titre, mais d'un autre organe :
// une qualité de membre à l'administration, un mandat à l'assemblée générale. 2, administrateur et
// membre, a voix dans les deux : seul le titre cité n'est pas de l'organe.
#[test]
fn sec_015_titre_d_un_autre_organe_refuse() {
    let x = repliee(&faits_avec_decisions());
    for (organe_id, d, titre) in [(administration(), 2, q(2)), (assemblee(), 1, m(2))] {
        assert_eq!(
            proposer(&x, 2, &proposition(3, organe_id, titre)),
            Err(ErreurDomaine::SansTitre),
            "proposer sous {titre:?}"
        );
        assert_eq!(
            voter(&x, 2, decision(d), titre, ValeurVoix::Pour),
            Err(ErreurDomaine::SansTitre),
            "voter sous {titre:?}"
        );
    }
}

// @security — SEC-015 : le genre du titre compte. L'identifiant d'un titre ouvert de l'acteur, cité
// sous l'autre genre, ne donne voix ni dans l'un ni dans l'autre organe.
#[test]
fn sec_015_titre_cite_sous_un_autre_genre_refuse() {
    let x = repliee(&faits_avec_decisions());
    let faux_mandat = Titre::Mandat(MandatId::from_uuid(*qualite(2).as_uuid()));
    let fausse_qualite = Titre::QualiteDeMembre(QualiteId::from_uuid(*mandat(2).as_uuid()));
    for titre in [faux_mandat, fausse_qualite] {
        for (organe_id, d) in [(assemblee(), 1), (administration(), 2)] {
            assert_eq!(
                proposer(&x, 2, &proposition(3, organe_id, titre)),
                Err(ErreurDomaine::SansTitre),
                "{titre:?}"
            );
            assert_eq!(
                voter(&x, 2, decision(d), titre, ValeurVoix::Pour),
                Err(ErreurDomaine::SansTitre),
                "{titre:?}"
            );
        }
    }
}

// @security — SEC-015, SEC-016 : sous le titre d'autrui, on n'apprend pas ce qu'il a voté. La même
// valeur n'est pas « sans effet », une autre n'est pas « déjà exprimée ».
#[test]
fn sec_015_voix_d_autrui_ni_rejouee_ni_revelee() {
    let mut faits = faits_avec_decisions();
    faits.push(voix(decision(1), q(1), ValeurVoix::Pour));
    let x = repliee(&faits);
    for valeur in [ValeurVoix::Pour, ValeurVoix::Contre] {
        assert_eq!(
            voter(&x, 2, decision(1), q(1), valeur),
            Err(ErreurDomaine::SansTitre),
            "{valeur:?}"
        );
    }
}

/// Un second défaut de chaque sorte, dans une proposition à l'administration : identifiant pris, égal à un
/// autre ou à celui de l'entité, objet inconnu, titre déjà ouvert, organe sans mandat, correction inconnue.
fn propositions_defectueuses() -> Vec<Proposition> {
    let base = || proposition(3, administration(), m(1));
    let admettre = |id: Uuid, n| Objet::AdmettreMembre {
        personne: personne(n),
        qualite_id: QualiteId::from_uuid(id),
    };
    let ouvrir = |organe_id, id: Uuid, n| Objet::OuvrirMandat {
        organe_id,
        personne: personne(n),
        mandat_id: MandatId::from_uuid(id),
    };
    let (egal, entite) = (*decision(3).as_uuid(), *e().as_uuid());
    let (pris, neuf) = (*assemblee().as_uuid(), Uuid::from_u128(0x777));
    let organe_inconnu = OrganeId::from_uuid(inconnu());
    let mut cas = Vec::new();
    for id in [*decision(1).as_uuid(), pris, entite] {
        cas.push(Proposition {
            decision_id: DecisionId::from_uuid(id),
            ..base()
        });
    }
    cas.push(Proposition {
        corrige: Some(DecisionId::from_uuid(inconnu())),
        ..base()
    });
    for objet in [
        admettre(egal, 9),
        admettre(entite, 9),
        admettre(*qualite(1).as_uuid(), 9),
        admettre(pris, 9),
        admettre(neuf, 1),
        ouvrir(administration(), egal, 3),
        ouvrir(administration(), entite, 3),
        ouvrir(administration(), *mandat(1).as_uuid(), 3),
        ouvrir(administration(), pris, 3),
        ouvrir(administration(), neuf, 1),
        ouvrir(assemblee(), neuf, 3),
        ouvrir(organe_inconnu, neuf, 3),
        Objet::RetirerMembre {
            qualite_id: QualiteId::from_uuid(inconnu()),
        },
        Objet::CloreMandat {
            mandat_id: MandatId::from_uuid(inconnu()),
        },
        Objet::DurcirPlafond {
            organe_id: organe_inconnu,
            plafond: Niveau(2),
        },
    ] {
        cas.push(Proposition { objet, ..base() });
    }
    cas
}

// @security — SEC-015, décision du PO du 2026-12-29 (le titre se juge avant tout autre défaut) : qui n'a pas
// voix dans l'organe reçoit `SansTitre`, quel que soit le second défaut de sa proposition. Le refus ne dit
// ni qui est membre ou administrateur, ni quel objet existe. 3 cite son titre d'un autre organe, celui
// d'autrui ou un titre inventé ; 9 n'est rien. Sous le mandat de 1, chaque défaut est bien un refus, et un autre.
#[test]
fn sec_015_sans_titre_le_refus_ne_dit_rien_de_l_objet() {
    let x = repliee(&faits_avec_decisions());
    for p in propositions_defectueuses() {
        let seul = proposer(&x, 1, &p);
        assert!(
            seul.is_err() && seul != Err(ErreurDomaine::SansTitre),
            "{seul:?} : {p:?}"
        );
        for (n, titre) in [(3, q(3)), (3, m(1)), (3, m(8)), (9, m(1)), (9, m(9))] {
            let p = Proposition { titre, ..p.clone() };
            assert_eq!(
                proposer(&x, n, &p),
                Err(ErreurDomaine::SansTitre),
                "{n} : {p:?}"
            );
        }
    }
}

// @security — SEC-015, I-3, décision du PO du 2026-12-29 : en constitution, où personne n'a de titre, un second
// défaut ne change pas la réponse, organe inconnu compris, même pour le fondateur sous le mandat annoncé.
#[test]
fn sec_015_en_constitution_le_refus_ne_dit_rien_de_l_objet() {
    let x = repliee(&constitution()[..3]);
    let mut cas = propositions_defectueuses();
    cas.push(proposition(3, OrganeId::from_uuid(inconnu()), m(1)));
    for p in cas {
        for (n, titre) in [(1, m(1)), (1, q(1)), (3, q(3)), (9, m(9))] {
            let p = Proposition { titre, ..p.clone() };
            assert_eq!(
                proposer(&x, n, &p),
                Err(ErreurDomaine::SansTitre),
                "{n} : {p:?}"
            );
        }
    }
}

// @security — SEC-016, I-10, R-21, QP5 : la première voix est définitive. Une valeur différente sous le
// même titre est refusée, quelle qu'elle soit, et la première se relit inchangée.
#[test]
fn sec_016_premiere_voix_definitive() {
    use ValeurVoix::{Abstention, Contre, Pour};
    for (rang, titre) in [(0, q(2)), (1, m(2))] {
        for premiere in [Pour, Contre, Abstention] {
            let mut faits = faits_avec_decisions();
            let d = repliee(&faits).decisions()[rang].decision_id;
            faits.push(voix(d, titre, premiere));
            let x = repliee(&faits);
            for autre in [Pour, Contre, Abstention] {
                if autre != premiere {
                    assert_eq!(
                        voter(&x, 2, d, titre, autre),
                        Err(ErreurDomaine::VoixDejaExprimee),
                        "{premiere:?} puis {autre:?}"
                    );
                }
            }
            let lues: Vec<_> = x.decisions()[rang].voix.iter().map(|v| v.valeur).collect();
            assert_eq!(lues, [premiere]);
        }
    }
}

// @negative — R-8 : proposer ou voter sur une entité inconnue.
#[test]
fn r8_entite_inconnue_refusee() {
    let p = proposition(1, assemblee(), q(1));
    assert_eq!(
        Entite::proposer_decision(None, &personne(1), Personne, &p),
        Err(ErreurDomaine::ObjetInconnu)
    );
    let v = ValeurVoix::Pour;
    assert_eq!(
        Entite::voter(None, &personne(1), Personne, decision(1), q(1), v),
        Err(ErreurDomaine::ObjetInconnu)
    );
}

// @negative — I-3, R-10, décision du PO du 2026-12-29 : une entité en constitution n'accepte que des
// consentements. Aucun titre n'y est ouvert : proposer et voter sont refusés `SansTitre`, même sous la
// qualité ou le mandat annoncés, que l'acteur ait consenti (1), pas encore (3), ou ne soit pas cité (9).
// La constitution finie, les mêmes demandes de 1 passent, ou disent la décision inconnue.
#[test]
fn i3_entite_en_constitution_ni_proposition_ni_voix() {
    let x = repliee(&constitution()[..3]);
    let finie = constituee();
    for (organe_id, titre) in [(assemblee(), q(1)), (administration(), m(1))] {
        let p = proposition(1, organe_id, titre);
        for n in [1, 3, 9] {
            assert_eq!(
                proposer(&x, n, &p),
                Err(ErreurDomaine::SansTitre),
                "proposer {n} {titre:?}"
            );
            assert_eq!(
                voter(&x, n, decision(1), titre, ValeurVoix::Pour),
                Err(ErreurDomaine::SansTitre),
                "voter {n} {titre:?}"
            );
        }
        assert!(proposer(&finie, 1, &p).is_ok(), "{titre:?}");
        assert_eq!(
            voter(&finie, 1, decision(1), titre, ValeurVoix::Pour),
            Err(ErreurDomaine::ObjetInconnu),
            "{titre:?}"
        );
    }
}

// @negative — R-13 : un organe, une décision ou une décision corrigée que l'entité ne connaît pas. Une
// décision ne se corrige pas elle-même : elle n'existe pas encore.
#[test]
fn r13_organe_decision_ou_correction_inconnus_refuses() {
    let x = repliee(&faits_avec_decisions());
    let base = || proposition(3, assemblee(), q(1));
    for p in [
        Proposition {
            organe_id: OrganeId::from_uuid(inconnu()),
            ..base()
        },
        Proposition {
            corrige: Some(DecisionId::from_uuid(inconnu())),
            ..base()
        },
        Proposition {
            corrige: Some(decision(3)),
            ..base()
        },
    ] {
        assert_eq!(
            proposer(&x, 1, &p),
            Err(ErreurDomaine::ObjetInconnu),
            "{p:?}"
        );
    }
    assert!(proposer(&x, 1, &base()).is_ok());
    assert_eq!(
        voter(&x, 1, decision(3), q(1), ValeurVoix::Pour),
        Err(ErreurDomaine::ObjetInconnu)
    );
}

// @negative — R-14 : un `decision_id` déjà pris par une décision, de cet organe ou de l'autre, fût-elle
// identique.
#[test]
fn r14_decision_id_deja_pris_refuse() {
    let x = repliee(&faits_avec_decisions());
    for n in [1, 2] {
        assert_eq!(
            proposer(&x, 1, &proposition(n, assemblee(), q(1))),
            Err(ErreurDomaine::ObjetExistant),
            "{n}"
        );
    }
}

// @negative — R-14 : une qualité ou un mandat à créer sous l'identifiant d'une qualité ou d'un mandat
// qui existe.
#[test]
fn r14_qualite_ou_mandat_a_creer_deja_utilise_refuse() {
    let x = constituee();
    for n in [1, 2, 3] {
        let objet = Objet::AdmettreMembre {
            personne: personne(9),
            qualite_id: qualite(n),
        };
        assert_eq!(
            proposer_objet(&x, 1, objet),
            Err(ErreurDomaine::ObjetExistant),
            "qualité {n}"
        );
    }
    for n in [1, 2] {
        let objet = Objet::OuvrirMandat {
            organe_id: administration(),
            personne: personne(3),
            mandat_id: mandat(n),
        };
        assert_eq!(
            proposer_objet(&x, 1, objet),
            Err(ErreurDomaine::ObjetExistant),
            "mandat {n}"
        );
    }
}

// @negative — R-14 (« déjà utilisé dans l'entité », décision du PO du 2026-12-28) : l'identifiant d'un
// objet d'un autre genre (organe, qualité, mandat, décision) est pris aussi.
#[test]
fn r14_identifiant_d_un_autre_genre_refuse() {
    let x = repliee(&faits_avec_decisions());
    let base = || proposition(3, assemblee(), q(1));
    let (ag, adm, qualite_1, mandat_1, decision_1) = (
        *assemblee().as_uuid(),
        *administration().as_uuid(),
        *qualite(1).as_uuid(),
        *mandat(1).as_uuid(),
        *decision(1).as_uuid(),
    );
    let mut cas = Vec::new();
    for pris in [ag, adm, qualite_1, mandat_1] {
        cas.push(Proposition {
            decision_id: DecisionId::from_uuid(pris),
            ..base()
        });
    }
    for pris in [ag, adm, mandat_1, decision_1] {
        cas.push(Proposition {
            objet: Objet::AdmettreMembre {
                personne: personne(9),
                qualite_id: QualiteId::from_uuid(pris),
            },
            ..base()
        });
    }
    for pris in [ag, adm, qualite_1, decision_1] {
        cas.push(Proposition {
            objet: Objet::OuvrirMandat {
                organe_id: administration(),
                personne: personne(3),
                mandat_id: MandatId::from_uuid(pris),
            },
            ..base()
        });
    }
    for p in cas {
        assert_eq!(
            proposer(&x, 1, &p),
            Err(ErreurDomaine::ObjetExistant),
            "{p:?}"
        );
    }
}

// @negative — R-15 : un objet qui cite une qualité, un mandat ou un organe que l'entité ne connaît pas.
// Le même identifiant sous un autre genre ne les fait pas connaître.
#[test]
fn r15_objet_qui_cite_un_inconnu_refuse() {
    let x = constituee();
    let organe_inconnu = OrganeId::from_uuid(inconnu());
    for objet in [
        Objet::RetirerMembre {
            qualite_id: QualiteId::from_uuid(inconnu()),
        },
        Objet::RetirerMembre {
            qualite_id: QualiteId::from_uuid(*mandat(1).as_uuid()),
        },
        Objet::CloreMandat {
            mandat_id: MandatId::from_uuid(inconnu()),
        },
        Objet::CloreMandat {
            mandat_id: MandatId::from_uuid(*qualite(1).as_uuid()),
        },
        mandat_de_3(organe_inconnu),
        Objet::DurcirPlafond {
            organe_id: organe_inconnu,
            plafond: Niveau(2),
        },
    ] {
        assert_eq!(
            proposer_objet(&x, 1, objet.clone()),
            Err(ErreurDomaine::ObjetInconnu),
            "{objet:?}"
        );
    }
}

// @negative — R-17, I-7 : admettre une personne dont la qualité est ouverte, fût-elle celle qui propose.
#[test]
fn r17_admettre_un_membre_deja_admis_refuse() {
    let x = constituee();
    let admettre = |n| Objet::AdmettreMembre {
        personne: personne(n),
        qualite_id: qualite(9),
    };
    for n in [1, 2, 3] {
        assert_eq!(
            proposer_objet(&x, 1, admettre(n)),
            Err(ErreurDomaine::TitreDejaOuvert),
            "{n}"
        );
    }
    assert!(proposer_objet(&x, 1, admettre(9)).is_ok());
}

// @negative — R-18, I-8 : un second mandat pour un administrateur, dans le même organe.
#[test]
fn r18_second_mandat_dans_le_meme_organe_refuse() {
    let x = constituee();
    let ouvrir = |n| Objet::OuvrirMandat {
        organe_id: administration(),
        personne: personne(n),
        mandat_id: mandat(9),
    };
    for n in [1, 2] {
        assert_eq!(
            proposer_objet(&x, 3, ouvrir(n)),
            Err(ErreurDomaine::TitreDejaOuvert),
            "{n}"
        );
    }
    assert!(proposer_objet(&x, 3, ouvrir(3)).is_ok());
}

// @negative — R-19, I-8, QP3 : aucun mandat à l'assemblée générale. L'organe jugé est celui que cite
// l'objet, pas celui à qui l'on propose : le refus vaut dans les deux, et le mandat à
// l'administration se propose dans les deux.
#[test]
fn r19_mandat_a_l_assemblee_generale_refuse() {
    let x = constituee();
    for (organe_id, titre) in [(assemblee(), q(1)), (administration(), m(1))] {
        let p = |vise| Proposition {
            objet: mandat_de_3(vise),
            ..proposition(1, organe_id, titre)
        };
        assert_eq!(
            proposer(&x, 1, &p(assemblee())),
            Err(ErreurDomaine::OrganeInadmis)
        );
        assert!(proposer(&x, 1, &p(administration())).is_ok());
    }
}

/// Les deux actes de la story, par une nature `n`, dans chaque situation, sous un titre valable.
fn actes_par(n: NatureActeur) -> Vec<Option<ErreurDomaine>> {
    let en_constitution = repliee(&[proposee()]);
    let constituee = repliee(&faits_avec_decisions());
    [None, Some(&en_constitution), Some(&constituee)]
        .into_iter()
        .flat_map(|x| {
            let p = proposition(3, assemblee(), q(1));
            [
                Entite::proposer_decision(x, &personne(1), n, &p).err(),
                Entite::voter(x, &personne(1), n, decision(1), q(1), ValeurVoix::Pour).err(),
            ]
        })
        .collect()
}

// @security — SEC-014, I-1, NFR-E01, R-4 (garde de second rang) : ni un agent ni un service ne propose
// ni ne vote, dans aucune situation, fût-ce sous l'identifiant et le titre d'un membre. Une personne le
// peut.
#[test]
fn sec_014_ni_agent_ni_service_ne_propose_ni_ne_vote() {
    for n in [Agent, Service] {
        assert_eq!(
            actes_par(n),
            [Some(ErreurDomaine::NatureNonAdmise); 6],
            "{n:?}"
        );
    }
    let par_une_personne = actes_par(Personne);
    assert!(!par_une_personne.contains(&Some(ErreurDomaine::NatureNonAdmise)));
    assert_eq!(par_une_personne[4..], [None, None]);
}

// @negative — I-2 : le repli refuse une décision ou une voix d'une autre entité.
#[test]
fn i2_decision_ou_voix_d_une_autre_entite_refusee_au_repli() {
    let autre = EntiteId::from_uuid(inconnu());
    for etranger in [
        FaitEntite::DecisionProposee {
            entite_id: autre,
            proposition: proposition(3, assemblee(), q(1)),
        },
        FaitEntite::VoixExprimee {
            entite_id: autre,
            decision_id: decision(1),
            titre: q(1),
            valeur: ValeurVoix::Pour,
        },
    ] {
        let mut faits = faits_avec_decisions();
        assert!(Entite::replier(e(), &faits).is_ok());
        faits.push(etranger);
        assert_eq!(Entite::replier(e(), &faits), Err(ErreurRepli::AutreEntite));
    }
}

// @negative — une suite que les actes n'écrivent jamais ne se replie pas : décision ou voix sans
// entité, décision avant la constitution, décision redoublée, voix sur une décision inconnue, seconde
// voix sous le même titre, même de même valeur.
#[test]
fn suite_invalide_refusee_au_repli() {
    use ErreurRepli::{PremierFaitAttendu, TransitionInvalide};
    let d = || fait(proposition(1, assemblee(), q(1)));
    let v = |valeur| voix(decision(1), q(1), valeur);
    let suite = |fin: Vec<FaitEntite>| [constitution(), fin].concat();
    let (pour, contre) = (ValeurVoix::Pour, ValeurVoix::Contre);
    for (faits, attendu) in [
        (vec![d()], PremierFaitAttendu),
        (vec![v(pour)], PremierFaitAttendu),
        (vec![proposee(), d()], TransitionInvalide),
        (suite(vec![d(), d()]), TransitionInvalide),
        (suite(vec![v(pour)]), TransitionInvalide),
        (suite(vec![d(), v(pour), v(contre)]), TransitionInvalide),
        (suite(vec![d(), v(pour), v(pour)]), TransitionInvalide),
    ] {
        assert_eq!(Entite::replier(e(), &faits), Err(attendu), "{faits:?}");
    }
}

// @edge — FR-E10, I-13 : durcir le plafond de l'assemblée générale se propose, dans l'un et l'autre organe,
// comme celui de l'administration. Contrairement au mandat (R-19), aucun organe n'en est exclu.
#[test]
fn durcir_le_plafond_de_l_assemblee_generale_proposable() {
    let x = constituee();
    for (organe_id, titre) in [(assemblee(), q(1)), (administration(), m(1))] {
        let p = Proposition {
            objet: Objet::DurcirPlafond {
                organe_id: assemblee(),
                plafond: Niveau(2),
            },
            ..proposition(1, organe_id, titre)
        };
        assert_eq!(proposer(&x, 1, &p), Ok(fait(p)));
    }
}

// @security — SEC-015, décision du PO du 2026-12-29 : dans une entité constituée, qui n'y tient aucun titre
// reçoit `SansTitre`, que l'organe, la décision, l'objet ou `corrige` existent ou non. Qui en tient un
// apprend encore qu'ils sont inconnus (R-13, R-15).
#[test]
fn sec_015_sans_titre_que_l_objet_existe_ou_non() {
    let x = repliee(&faits_avec_decisions());
    let organe_inconnu = OrganeId::from_uuid(inconnu());
    let decision_inconnue = DecisionId::from_uuid(inconnu());
    let titre_invente = Titre::QualiteDeMembre(QualiteId::from_uuid(inconnu()));
    for titre in [q(1), m(1), titre_invente] {
        for organe_id in [assemblee(), organe_inconnu] {
            for corrige in [None, Some(decision_inconnue)] {
                let p = Proposition {
                    corrige,
                    ..proposition(3, organe_id, titre)
                };
                assert_eq!(proposer(&x, 9, &p), Err(ErreurDomaine::SansTitre), "{p:?}");
            }
        }
        for d in [decision(1), decision_inconnue] {
            assert_eq!(
                voter(&x, 9, d, titre, ValeurVoix::Pour),
                Err(ErreurDomaine::SansTitre),
                "{d:?} {titre:?}"
            );
        }
    }
}

// @security — SEC-015, décision du PO du 2026-12-29 : un titulaire qui cite le titre d'autrui reçoit
// `SansTitre`, même si l'organe ou la décision n'existe pas ; sous le sien, `ObjetInconnu` (R-13).
#[test]
fn sec_015_titre_d_autrui_sur_un_objet_inconnu_sans_titre() {
    let x = repliee(&faits_avec_decisions());
    let organe = OrganeId::from_uuid(inconnu());
    let decision_inconnue = DecisionId::from_uuid(inconnu());
    for (titre, attendu) in [
        (q(2), ErreurDomaine::SansTitre),
        (m(2), ErreurDomaine::SansTitre),
        (q(1), ErreurDomaine::ObjetInconnu),
        (m(1), ErreurDomaine::ObjetInconnu),
    ] {
        assert_eq!(
            proposer(&x, 1, &proposition(3, organe, titre)),
            Err(attendu),
            "proposer sous {titre:?}"
        );
        assert_eq!(
            voter(&x, 1, decision_inconnue, titre, ValeurVoix::Pour),
            Err(attendu),
            "voter sous {titre:?}"
        );
    }
}
