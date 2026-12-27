//! Story E1.1, domaine : constituer une entité (FR-E01, FR-E03, FR-E20 ; I-1 à I-6 ; table des
//! refus R-4, R-6 à R-9). Données fictives : personnes en identifiants opaques, UUID fixes.
//!
//! Les scénarios de bord prouvent l'**absence** de règle de droit : aucun minimum de fondateurs ni
//! d'administrateurs.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

use entite_domain::regles::{Effet, Situation, TABLE_DES_ACTES, exige_personne};
use entite_domain::{
    Acte, AdministrateurInitial, Constitution, Decision, Entite, EntiteId, ErreurDomaine,
    ErreurRepli, FaitEntite, Forme, MandatId, OrganeId, Pays, QualiteId, SituationEntite,
    TypeForme, TypeOrgane,
};
use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::enveloppe::NatureActeur::{self, Agent, Personne, Service};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use uuid::Uuid;

fn personne(n: u32) -> ActeurId {
    ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap()
}

const fn e() -> EntiteId {
    EntiteId::from_uuid(Uuid::from_u128(0x100))
}

fn qualite(n: u32) -> QualiteId {
    QualiteId::from_uuid(Uuid::from_u128(0x200 + u128::from(n)))
}

fn mandat(n: u32) -> MandatId {
    MandatId::from_uuid(Uuid::from_u128(0x300 + u128::from(n)))
}

const fn assemblee() -> OrganeId {
    OrganeId::from_uuid(Uuid::from_u128(0x102))
}

const fn administration() -> OrganeId {
    OrganeId::from_uuid(Uuid::from_u128(0x103))
}

const ASBL_BELGE: Forme = Forme {
    pays: Pays::Be,
    type_forme: TypeForme::Asbl,
};

/// Une constitution fictive : fondateurs `1..=n`, administrateurs initiaux `administrateurs`,
/// plafond 3, organe désigné : l'administration.
fn constitution(n: u32, administrateurs: &[u32]) -> Constitution {
    Constitution {
        forme: ASBL_BELGE,
        plafond: Niveau(3),
        fondateurs: (1..=n).map(personne).collect(),
        assemblee_generale: assemblee(),
        organe_administration: administration(),
        organe_designe: TypeOrgane::OrganeAdministration,
        qualites: (1..=n).map(qualite).collect(),
        administrateurs_initiaux: administrateurs
            .iter()
            .map(|a| AdministrateurInitial {
                personne: personne(*a),
                mandat_id: mandat(*a),
            })
            .collect(),
    }
}

const fn proposee(c: Constitution) -> FaitEntite {
    FaitEntite::ConstitutionProposee {
        entite_id: e(),
        constitution: c,
    }
}

fn consentie(n: u32) -> FaitEntite {
    FaitEntite::ConstitutionConsentie {
        entite_id: e(),
        fondateur: personne(n),
    }
}

/// L'entité repliée de `faits`, qui doit exister.
fn repliee(faits: &[FaitEntite]) -> Entite {
    Entite::replier(e(), faits)
        .expect("les faits se replient")
        .expect("l'entité existe")
}

// @happy — FR-E01, FR-E03, QA-1 : les fondateurs 1 et 2 consentent ; l'entité est constituée au
// dernier consentement, avec exactement un organe de chaque type, l'organe désigné, une qualité par
// fondateur (dans l'ordre des fondateurs) et le mandat de l'administrateur initial.
#[test]
fn deux_fondateurs_deux_consentements_une_entite() {
    let fait = Entite::proposer_constitution(None, Personne, e(), constitution(2, &[1]));
    assert_eq!(fait, Ok(proposee(constitution(2, &[1]))));
    let mut faits = vec![fait.unwrap()];
    for n in [1, 2] {
        let decision =
            Entite::consentir_constitution(Some(&repliee(&faits)), &personne(n), Personne);
        assert_eq!(decision, Ok(Decision::Fait(consentie(n))));
        faits.push(consentie(n));
    }
    let entite = repliee(&faits);
    assert_eq!(entite.entite_id(), e());
    assert_eq!(entite.version(), Version(3));
    assert_eq!(entite.situation(), SituationEntite::Constituee);
    assert_eq!(entite.forme(), (ASBL_BELGE, 1));
    assert_eq!(entite.plafond(), Niveau(3));

    let mut organes: Vec<_> = entite
        .organes()
        .iter()
        .map(|o| (o.organe_id, o.type_organe))
        .collect();
    organes.sort_by_key(|(id, _)| *id.as_uuid());
    assert_eq!(
        organes,
        [
            (assemblee(), TypeOrgane::AssembleeGenerale),
            (administration(), TypeOrgane::OrganeAdministration),
        ]
    );
    assert_eq!(entite.organe_designe(), TypeOrgane::OrganeAdministration);
    assert_eq!(
        entite.fondateurs(),
        [(personne(1), true), (personne(2), true)]
    );
    let qualites: Vec<_> = entite
        .qualites()
        .iter()
        .map(|q| (q.qualite_id, q.personne.clone(), q.ouverte_en))
        .collect();
    assert_eq!(
        qualites,
        [
            (qualite(1), personne(1), Version(3)),
            (qualite(2), personne(2), Version(3)),
        ]
    );
    let mandats: Vec<_> = entite
        .mandats()
        .iter()
        .map(|m| (m.mandat_id, m.organe_id, m.personne.clone(), m.ouvert_en))
        .collect();
    assert_eq!(
        mandats,
        [(mandat(1), administration(), personne(1), Version(3))]
    );
}

// @happy — I-3 : tant qu'un fondateur cité n'a pas consenti, l'entité reste en constitution, sans
// qualité ni mandat ; ce qui est proposé se lit (forme, plafond, organes, consentements).
#[test]
fn sans_le_dernier_consentement_rien_ne_s_ouvre() {
    for (faits, consentis) in [
        (vec![proposee(constitution(2, &[1]))], [false, false]),
        (
            vec![proposee(constitution(2, &[1])), consentie(1)],
            [true, false],
        ),
        (
            vec![proposee(constitution(2, &[1])), consentie(2)],
            [false, true],
        ),
    ] {
        let entite = repliee(&faits);
        assert_eq!(entite.situation(), SituationEntite::EnConstitution);
        assert!(entite.qualites().is_empty() && entite.mandats().is_empty());
        assert_eq!(
            entite.fondateurs(),
            [(personne(1), consentis[0]), (personne(2), consentis[1])]
        );
        assert_eq!(entite.plafond(), Niveau(3));
        assert_eq!(entite.organes().len(), 2);
    }
}

// @edge — l'ordre des consentements ne compte pas : au dernier, quel qu'il soit, l'entité est
// constituée, et les qualités suivent l'ordre des fondateurs cités, pas celui des consentements.
#[test]
fn ordre_des_consentements_indifferent() {
    let entite = repliee(&[
        proposee(constitution(3, &[2])),
        consentie(3),
        consentie(1),
        consentie(2),
    ]);
    assert_eq!(entite.situation(), SituationEntite::Constituee);
    let qualites: Vec<_> = entite
        .qualites()
        .iter()
        .map(|q| (q.qualite_id, q.personne.clone(), q.ouverte_en))
        .collect();
    assert_eq!(
        qualites,
        [1, 2, 3].map(|n| (qualite(n), personne(n), Version(4)))
    );
}

// @edge — I-3, QP1 : un seul fondateur cité, qui consent seul, constitue l'entité. Aucun minimum de
// fondateurs n'est codé (règle nommée asbl-deux-membres).
#[test]
fn un_seul_fondateur_constitue_l_entite() {
    let seul = proposee(constitution(1, &[1]));
    assert_eq!(
        repliee(std::slice::from_ref(&seul)).situation(),
        SituationEntite::EnConstitution
    );
    let entite = repliee(&[seul, consentie(1)]);
    assert_eq!(entite.situation(), SituationEntite::Constituee);
    assert_eq!(entite.qualites().len(), 1);
    assert_eq!(entite.mandats().len(), 1);
}

// @edge — I-5, QA-3 : une liste d'administrateurs initiaux vide est admise, comme tous les
// fondateurs administrateurs. Aucun minimum n'est codé (asbl-deux-administrateurs).
#[test]
fn administrateurs_initiaux_de_zero_a_tous() {
    for administrateurs in [vec![], vec![2], vec![1, 2]] {
        let c = constitution(2, &administrateurs);
        let fait = Entite::proposer_constitution(None, Personne, e(), c.clone());
        assert_eq!(fait, Ok(proposee(c.clone())), "{administrateurs:?}");
        let entite = repliee(&[proposee(c), consentie(1), consentie(2)]);
        assert_eq!(entite.situation(), SituationEntite::Constituee);
        let personnes: Vec<_> = entite
            .mandats()
            .iter()
            .map(|m| m.personne.clone())
            .collect();
        assert_eq!(
            personnes,
            administrateurs
                .iter()
                .map(|n| personne(*n))
                .collect::<Vec<_>>()
        );
    }
}

// @edge — I-6, Q4 : l'organe désigné est l'un ou l'autre des deux organes, tel que proposé.
#[test]
fn organe_designe_tel_que_propose() {
    for designe in [
        TypeOrgane::AssembleeGenerale,
        TypeOrgane::OrganeAdministration,
    ] {
        let c = Constitution {
            organe_designe: designe,
            ..constitution(1, &[])
        };
        assert_eq!(repliee(&[proposee(c)]).organe_designe(), designe);
    }
}

// @edge — I-4 : le second consentement du même fondateur est sans effet et rend la version du
// premier, avant comme après la constitution.
#[test]
fn second_consentement_du_meme_fondateur_sans_effet() {
    let mut faits = vec![proposee(constitution(2, &[])), consentie(1)];
    let redite = |faits: &[FaitEntite]| {
        Entite::consentir_constitution(Some(&repliee(faits)), &personne(1), Personne)
    };
    assert_eq!(
        redite(&faits),
        Ok(Decision::SansEffet {
            version: Version(2)
        })
    );
    faits.push(consentie(2));
    assert_eq!(
        redite(&faits),
        Ok(Decision::SansEffet {
            version: Version(2)
        })
    );
}

// @negative — R-6 : proposer sous l'identifiant d'une entité qui existe, en constitution ou
// constituée, est refusé, la structure fût-elle identique.
#[test]
fn r6_proposition_sur_une_entite_existante_refusee() {
    let c = constitution(1, &[]);
    for faits in [
        vec![proposee(c.clone())],
        vec![proposee(c.clone()), consentie(1)],
    ] {
        assert_eq!(
            Entite::proposer_constitution(Some(&repliee(&faits)), Personne, e(), c.clone()),
            Err(ErreurDomaine::ObjetExistant)
        );
    }
}

// @negative — R-7, I-5, QA-3 : un administrateur initial qui n'est pas un fondateur cité.
#[test]
fn r7_administrateur_initial_hors_des_fondateurs_refuse() {
    for administrateurs in [vec![3], vec![1, 3]] {
        assert_eq!(
            Entite::proposer_constitution(None, Personne, e(), constitution(2, &administrateurs)),
            Err(ErreurDomaine::ConstitutionIncoherente),
            "{administrateurs:?}"
        );
    }
}

// @negative — R-7 : une qualité par fondateur, ni moins ni plus.
#[test]
fn r7_nombre_de_qualites_different_des_fondateurs_refuse() {
    for qualites in [vec![], vec![1], vec![1, 2, 3]] {
        let c = Constitution {
            qualites: qualites.iter().map(|n| qualite(*n)).collect(),
            ..constitution(2, &[1])
        };
        assert_eq!(
            Entite::proposer_constitution(None, Personne, e(), c),
            Err(ErreurDomaine::ConstitutionIncoherente),
            "{qualites:?}"
        );
    }
}

// @negative — R-7 : un identifiant d'organe, de qualité ou de mandat répété dans la charge, entre
// objets du même genre ou de genres différents (lecture : tous les identifiants sont distincts).
#[test]
fn r7_identifiant_repete_refuse() {
    let base = || constitution(2, &[1, 2]);
    let mut cas = vec![
        (
            "un organe pour deux",
            Constitution {
                organe_administration: assemblee(),
                ..base()
            },
        ),
        (
            "une qualité pour deux",
            Constitution {
                qualites: vec![qualite(1), qualite(1)],
                ..base()
            },
        ),
        (
            "une qualité du nom d'un organe",
            Constitution {
                qualites: vec![qualite(1), QualiteId::from_uuid(*assemblee().as_uuid())],
                ..base()
            },
        ),
    ];
    for (nom, id) in [
        ("un mandat pour deux", mandat(1)),
        (
            "un mandat du nom d'une qualité",
            MandatId::from_uuid(*qualite(1).as_uuid()),
        ),
        (
            "un mandat du nom d'un organe",
            MandatId::from_uuid(*administration().as_uuid()),
        ),
    ] {
        let mut c = base();
        c.administrateurs_initiaux[1].mandat_id = id;
        cas.push((nom, c));
    }
    for (nom, c) in cas {
        assert_eq!(
            Entite::proposer_constitution(None, Personne, e(), c),
            Err(ErreurDomaine::ConstitutionIncoherente),
            "{nom}"
        );
    }
}

// @negative — R-7, I-2 : l'identifiant de l'entité repris pour un organe, une qualité ou un mandat
// (lecture stricte, en attente du PO dans `PROJET.md`).
#[test]
fn r7_identifiant_de_l_entite_repris_refuse() {
    let repris = *e().as_uuid();
    let mut cas = [(); 4].map(|()| constitution(2, &[1, 2]));
    cas[0].assemblee_generale = OrganeId::from_uuid(repris);
    cas[1].organe_administration = OrganeId::from_uuid(repris);
    cas[2].qualites[1] = QualiteId::from_uuid(repris);
    cas[3].administrateurs_initiaux[1].mandat_id = MandatId::from_uuid(repris);
    for (rang, c) in cas.into_iter().enumerate() {
        assert_eq!(
            Entite::proposer_constitution(None, Personne, e(), c),
            Err(ErreurDomaine::ConstitutionIncoherente),
            "{rang}"
        );
    }
}

// @negative — I-8 (une personne a au plus un mandat ouvert par organe) dès la constitution : la
// même personne citée deux fois parmi les administrateurs, sous deux mandats. Le code n'est pas
// dans la table des refus pour ce cas ; lecture : une charge incohérente, comme R-7, et non
// `titre_deja_ouvert`, qui suppose un mandat déjà ouvert.
#[test]
fn i8_personne_deux_fois_administrateur_refusee() {
    let mut c = constitution(2, &[1, 2]);
    c.administrateurs_initiaux[1].personne = personne(1);
    assert_eq!(
        Entite::proposer_constitution(None, Personne, e(), c),
        Err(ErreurDomaine::ConstitutionIncoherente)
    );
}

// @negative — I-3, I-4, R-7 : un fondateur cité deux fois. Il ne consent qu'une fois : l'entité ne
// serait jamais constituée. Le contrat le refuse déjà ; le domaine ne s'y fie pas.
#[test]
fn r7_fondateur_cite_deux_fois_refuse() {
    let mut c = constitution(2, &[1]);
    c.fondateurs[1] = personne(1);
    assert_eq!(
        Entite::proposer_constitution(None, Personne, e(), c),
        Err(ErreurDomaine::ConstitutionIncoherente)
    );
}

// @edge — R-7 : le doublon est vu où qu'il soit, ni seulement entre voisins, ni seulement avec le
// premier fondateur.
#[test]
fn r7_fondateur_repete_a_toute_place_refuse() {
    for (copie, original) in [(1, 0), (2, 0), (2, 1)] {
        let mut c = constitution(3, &[1]);
        c.fondateurs[copie] = c.fondateurs[original].clone();
        assert_eq!(
            Entite::proposer_constitution(None, Personne, e(), c),
            Err(ErreurDomaine::ConstitutionIncoherente),
            "{copie} répète {original}"
        );
    }
}

// @negative — R-8 : consentir à une entité inconnue.
#[test]
fn r8_consentement_a_une_entite_inconnue_refuse() {
    assert_eq!(
        Entite::consentir_constitution(None, &personne(1), Personne),
        Err(ErreurDomaine::ObjetInconnu)
    );
}

// @negative — R-9, I-4 : seul un fondateur cité consent. Une autre personne est refusée,
// avant comme après la constitution.
#[test]
fn r9_consentement_d_une_personne_non_citee_refuse() {
    let mut faits = vec![proposee(constitution(1, &[]))];
    for _ in 0..2 {
        assert_eq!(
            Entite::consentir_constitution(Some(&repliee(&faits)), &personne(9), Personne),
            Err(ErreurDomaine::SansTitre)
        );
        faits.push(consentie(1));
    }
}

/// Les deux actes de la story, par une nature `n`, dans chaque situation.
fn actes_par(n: NatureActeur) -> Vec<Option<ErreurDomaine>> {
    let en_constitution = repliee(&[proposee(constitution(2, &[]))]);
    let constituee = repliee(&[proposee(constitution(1, &[])), consentie(1)]);
    [None, Some(&en_constitution), Some(&constituee)]
        .into_iter()
        .flat_map(|x| {
            [
                Entite::proposer_constitution(x, n, e(), constitution(2, &[])).err(),
                Entite::consentir_constitution(x, &personne(1), n).err(),
            ]
        })
        .collect()
}

// @security — SEC-014, I-1, NFR-E01, R-4 (garde de second rang) : ni un agent ni un service ne
// propose ou ne consent, dans aucune situation, fût-ce sous l'identifiant d'un fondateur cité ; une
// personne n'est jamais refusée pour sa nature.
#[test]
fn sec_014_nature_autre_que_personne_refusee_par_le_domaine() {
    for n in [Agent, Service] {
        assert_eq!(
            actes_par(n),
            [Some(ErreurDomaine::NatureNonAdmise); 6],
            "{n:?}"
        );
    }
    assert!(!actes_par(Personne).contains(&Some(ErreurDomaine::NatureNonAdmise)));
}

// @security — SEC-014, I-1 : la table a une ligne par acte, une case par situation, une source ;
// chaque ligne n'admet que la nature `Personne`, et le cas d'usage en tire son exigence.
#[test]
fn sec_014_table_des_actes_exhaustive_et_reservee_aux_personnes() {
    assert_eq!(TABLE_DES_ACTES.len(), Acte::TOUS.len());
    for a in Acte::TOUS {
        let lignes: Vec<_> = TABLE_DES_ACTES.iter().filter(|r| r.acte == a).collect();
        assert_eq!(lignes.len(), 1, "{a:?}");
        assert_eq!(lignes[0].natures, [Personne], "{a:?}");
        assert!(!lignes[0].source.is_empty(), "{a:?}");
        for s in Situation::TOUTES {
            let cases = lignes[0].effets.iter().filter(|(x, _)| *x == s).count();
            assert_eq!(cases, 1, "{a:?} × {s:?}");
        }
        assert!(exige_personne(a), "{a:?}");
    }
    let effet = |a: Acte, s: Situation| {
        TABLE_DES_ACTES
            .iter()
            .find(|r| r.acte == a)
            .and_then(|r| r.effets.iter().find(|(x, _)| *x == s))
            .map(|(_, e)| *e)
    };
    assert_eq!(
        effet(Acte::ProposerConstitution, Situation::Absente),
        Some(Effet::Enregistrer)
    );
    assert_eq!(
        effet(Acte::ConsentirConstitution, Situation::Absente),
        Some(Effet::Refuser(ErreurDomaine::ObjetInconnu))
    );
}

// @edge — aucun fait, aucune entité.
#[test]
fn flux_vide_aucune_entite() {
    assert_eq!(Entite::replier(e(), []), Ok(None));
}

// @negative — I-2 : le repli refuse un fait dont l'`entite_id` n'est pas celui du flux, au premier
// rang comme plus loin.
#[test]
fn i2_fait_d_une_autre_entite_refuse_au_repli() {
    let autre = EntiteId::from_uuid(Uuid::from_u128(0x999));
    let proposition_d_ailleurs = FaitEntite::ConstitutionProposee {
        entite_id: autre,
        constitution: constitution(1, &[]),
    };
    let consentement_d_ailleurs = FaitEntite::ConstitutionConsentie {
        entite_id: autre,
        fondateur: personne(1),
    };
    assert_eq!(
        Entite::replier(e(), &[proposition_d_ailleurs]),
        Err(ErreurRepli::AutreEntite)
    );
    assert_eq!(
        Entite::replier(
            e(),
            &[proposee(constitution(1, &[])), consentement_d_ailleurs]
        ),
        Err(ErreurRepli::AutreEntite)
    );
}

// @negative — une suite que les actes n'écrivent jamais ne se replie pas : consentement sans
// proposition, seconde proposition, consentement d'une personne non citée, consentement redoublé.
#[test]
fn suite_invalide_refusee_au_repli() {
    let p = || proposee(constitution(2, &[]));
    for (faits, attendu) in [
        (vec![consentie(1)], ErreurRepli::PremierFaitAttendu),
        (vec![p(), p()], ErreurRepli::SecondeProposition),
        (vec![p(), consentie(9)], ErreurRepli::TransitionInvalide),
        (
            vec![p(), consentie(1), consentie(1)],
            ErreurRepli::TransitionInvalide,
        ),
    ] {
        assert_eq!(Entite::replier(e(), &faits), Err(attendu), "{faits:?}");
    }
}
