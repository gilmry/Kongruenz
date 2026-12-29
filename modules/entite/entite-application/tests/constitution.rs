//! Story E1.1, cas d'usage : constituer une entité fictive « Belgique / ASBL » (FR-E01, FR-E03 ;
//! NFR-E01 à NFR-E04 ; SEC-014, SEC-019, SEC-021 ; table des refus R-1 à R-9, R-25, R-26). Chaque
//! refus nomme sa ligne et vérifie que rien n'est écrit, dans aucun flux.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use chrono::Duration;
use commun::{
    Banc, CONSENTIR, CONSTITUER, PROPOSER, TRACE, charge_consentir, charge_proposer, commande,
    consentir, id, maintenant, personne, proposer, recue_le,
};
use entite_application::{Emetteur, ErreurCommande, Politique};
use entite_domain::{SituationEntite, TypeOrgane};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::Verdict;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use kongruenz_kernel::enveloppe::{ActeurId, SessionId};
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::revocation::{Deconnexion, Revocations};
use kongruenz_kernel::time::OccurredAt;
use kongruenz_memoire::RevocationsMemoire;
use serde_json::{Value, json};
use uuid::Uuid;

/// La situation de l'entité, `None` si elle est inconnue.
async fn situation(b: &Banc, e: Uuid) -> Option<SituationEntite> {
    b.service.entite(e).await.unwrap().map(|x| x.situation())
}

// @happy — flux 1 du PRD § 9 (FR-E01, FR-E03, QA-1) : la personne 1 propose, 1 puis 2 consentent.
// L'entité est constituée au dernier consentement : un organe de chaque type, l'organe désigné,
// deux qualités, le mandat de 1 à l'administration ; trois entrées chaînées et signées, intactes.
#[tokio::test]
async fn flux_1_constituer_une_entite_a_deux_fondateurs() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let charge = charge_proposer(e, &[1, 2]);

    let a1 = b.executer(&commande(PROPOSER, &charge), &p1).await.unwrap();
    assert_eq!(a1.flux_type, contrat::FluxType::Entite);
    assert_eq!(a1.flux_id.as_str(), e.to_string());
    assert_eq!((a1.version.get(), a1.doublon), (1, false));
    let a2 = b.executer(&consentir(e), &p1).await.unwrap();
    assert_eq!((a2.version.get(), a2.doublon), (2, false));
    assert_eq!(
        situation(&b, e).await,
        Some(SituationEntite::EnConstitution)
    );
    let a3 = b.executer(&consentir(e), &p2).await.unwrap();
    assert_eq!((a3.version.get(), a3.doublon), (3, false));

    let entite = b.service.entite(e).await.unwrap().unwrap();
    assert_eq!(entite.situation(), SituationEntite::Constituee);
    assert_eq!(entite.entite_id().as_uuid(), &e);
    assert_eq!(entite.plafond(), Niveau(3));
    assert_eq!(entite.organe_designe(), TypeOrgane::OrganeAdministration);
    let organe = |t: TypeOrgane| -> Vec<String> {
        entite
            .organes()
            .iter()
            .filter(|o| o.type_organe == t)
            .map(|o| o.organe_id.to_string())
            .collect()
    };
    assert_eq!(entite.organes().len(), 2);
    assert_eq!(
        json!(organe(TypeOrgane::AssembleeGenerale)),
        json!([charge["organes"]["assemblee_generale"]])
    );
    assert_eq!(
        json!(organe(TypeOrgane::OrganeAdministration)),
        json!([charge["organes"]["organe_administration"]])
    );
    let qualites: Vec<Value> = entite
        .qualites()
        .iter()
        .map(|q| json!([q.qualite_id.to_string(), q.personne.to_string()]))
        .collect();
    assert_eq!(
        qualites,
        [
            json!([charge["qualites"][0], personne(1)]),
            json!([charge["qualites"][1], personne(2)]),
        ]
    );
    let mandats: Vec<Value> = entite
        .mandats()
        .iter()
        .map(|m| {
            json!([
                m.mandat_id.to_string(),
                m.organe_id.to_string(),
                m.personne.to_string()
            ])
        })
        .collect();
    assert_eq!(
        mandats,
        [json!([
            charge["administrateurs_initiaux"][0]["mandat_id"],
            charge["organes"]["organe_administration"],
            personne(1)
        ])]
    );

    let v = b.verdict(e).await;
    assert!(matches!(v, Verdict::Intacte { entrees: 3, .. }), "{v:?}");
    if let Verdict::Intacte { dernier_hash, .. } = v {
        assert_eq!(
            dernier_hash.map(|h| h.to_string()),
            Some(a3.hash_entree.as_str().to_owned())
        );
    }
}

// @happy — I-3 : la constitution dont 2 n'a pas consenti reste en constitution, sans qualité ni
// mandat. Proposer ne vaut pas consentir.
#[tokio::test]
async fn sans_le_second_consentement_l_entite_reste_en_constitution() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    b.executer(&consentir(e), &p1).await.unwrap();
    let entite = b.service.entite(e).await.unwrap().unwrap();
    assert_eq!(entite.situation(), SituationEntite::EnConstitution);
    assert!(entite.qualites().is_empty() && entite.mandats().is_empty());
    // Une entité dont rien n'est écrit est inconnue.
    assert_eq!(situation(&b, id()).await, None);
}

// @security — SEC-019, SEC-014 : la date de chaque fait est celle de l'horloge du serveur, l'acteur,
// sa nature, son rôle et son `jti` ceux du jeton ; la cause est la commande ; la charge du fait est
// celle de la commande. Un champ de date ou d'acteur glissé dans la charge ne se lit même pas.
#[tokio::test]
async fn sec_019_date_du_serveur_et_acteur_du_jeton() {
    use contrat::TypeMessage as T;
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let commandes = [
        (proposer(e, &[2]), &p1, T::EntiteConstitutionProposee),
        (consentir(e), &p2, T::EntiteConstitutionConsentie),
    ];
    for (c, emetteur, _) in &commandes {
        b.executer(c, emetteur).await.unwrap();
        for champ in ["survenu_le", "date", "acteur"] {
            let mut fautive = c.clone();
            fautive["charge"][champ] = json!(personne(9));
            assert!(serde_json::from_value::<contrat::Commande>(fautive).is_err());
        }
    }
    let entrees = b.flux_de(e).await;
    assert_eq!(entrees.len(), 2);
    for (entree, (c, emetteur, fait)) in entrees.iter().zip(&commandes) {
        let env = &entree.enveloppe;
        assert_eq!(
            contrat::TypeMessage::depuis_noyau(env.type_message()),
            Some(*fait)
        );
        assert_ne!(maintenant(), recue_le());
        assert_eq!(env.survenu_le(), maintenant());
        assert_eq!(env.acteur(), &emetteur.acteur);
        assert_eq!(env.nature_acteur(), Personne);
        assert_eq!(env.role(), &emetteur.role);
        assert_eq!(env.jeton_id(), &emetteur.jeton_id);
        assert_eq!(
            env.cause().map(|m| m.0.to_string()),
            c["message_id"].as_str().map(str::to_owned)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&entree.charge).unwrap(),
            c["charge"]
        );
    }
}

// @edge — FR-001 (PRD de la tranche) : le `trace_id` fourni par la commande se relit sur le fait ; sans lui, le fait
// porte la trace de la requête.
#[tokio::test]
async fn trace_de_la_commande_relue_sur_le_fait() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let fournie = "0af7651916cd43dd8448eb211c80319c";
    assert_ne!(fournie, TRACE);
    let mut c = proposer(e, &[1]);
    c["trace_id"] = json!(fournie);
    b.executer(&c, &p1).await.unwrap();
    b.executer(&consentir(e), &p1).await.unwrap();
    let traces: Vec<_> = b
        .flux_de(e)
        .await
        .iter()
        .map(|x| x.enveloppe.trace_id().to_string())
        .collect();
    assert_eq!(traces, [fournie, TRACE]);
}

// @happy — I-6, Q4 : l'assemblée générale proposée comme organe désigné se relit comme telle, en
// constitution puis constituée ; les deux organes gardent leur type.
#[tokio::test]
async fn assemblee_generale_designee_relue() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let mut c = proposer(e, &[1]);
    c["charge"]["organe_designe"] = json!("assemblee_generale");
    b.executer(&c, &p1).await.unwrap();
    for _ in 0..2 {
        let entite = b.service.entite(e).await.unwrap().unwrap();
        assert_eq!(entite.organe_designe(), TypeOrgane::AssembleeGenerale);
        assert_eq!(entite.organes().len(), 2);
        b.executer(&consentir(e), &p1).await.unwrap();
    }
}

// @edge — QP1, QA-3 : un seul fondateur, qui consent seul, et aucun administrateur initial :
// l'entité est constituée. Aucun minimum n'est codé (asbl-deux-membres, asbl-deux-administrateurs).
#[tokio::test]
async fn un_seul_fondateur_sans_administrateur_constitue_l_entite() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let mut c = proposer(e, &[1]);
    c["charge"]["administrateurs_initiaux"] = json!([]);
    b.executer(&c, &p1).await.unwrap();
    b.executer(&consentir(e), &p1).await.unwrap();
    let entite = b.service.entite(e).await.unwrap().unwrap();
    assert_eq!(entite.situation(), SituationEntite::Constituee);
    assert_eq!(entite.qualites().len(), 1);
    assert!(entite.mandats().is_empty());
}

// @edge — I-4 : un second consentement du même fondateur (autre message) est sans effet : il rend
// l'accusé du premier fait, marqué doublon, avant comme après la constitution.
#[tokio::test]
async fn second_consentement_du_meme_fondateur_sans_effet() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    let premier = b.executer(&consentir(e), &p1).await.unwrap();
    let second = b.executer(&consentir(e), &p1).await.unwrap();
    assert!(second.doublon);
    assert_eq!(second.fait_id, premier.fait_id);
    assert_eq!(
        situation(&b, e).await,
        Some(SituationEntite::EnConstitution)
    );
    b.executer(&consentir(e), &p2).await.unwrap();
    let troisieme = b.executer(&consentir(e), &p1).await.unwrap();
    assert!(troisieme.doublon);
    assert_eq!(troisieme.fait_id, premier.fait_id);
    assert_eq!(b.flux_de(e).await.len(), 3);
}

/// Envoie 100 fois `commande` ensemble : un fait neuf, 99 doublons du même fait, une entrée de plus.
async fn cent_envois(b: &Arc<Banc>, commande: &Value, e: &Emetteur) {
    let avant = b.magasin.ecritures();
    let mut taches = tokio::task::JoinSet::new();
    for _ in 0..100 {
        let (b, c, e) = (b.clone(), commande.clone(), e.clone());
        taches.spawn(async move { b.executer(&c, &e).await });
    }
    let accuses: Vec<contrat::Accuse> = taches
        .join_all()
        .await
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(accuses.iter().filter(|a| !a.doublon).count(), 1);
    assert!(accuses.iter().all(|a| a.fait_id == accuses[0].fait_id));
    let apres = b.magasin.ecritures();
    assert_eq!(apres, (avant.0 + 1, avant.1 + 1));
}

// @edge — NFR-E04 : chaque commande envoyée 100 fois en concurrence sous le même message laisse un
// fait et une entrée d'audit.
#[tokio::test]
async fn nfr_e04_cent_envois_du_meme_message_un_fait() {
    let b = Arc::new(Banc::new());
    let e = id();
    let p1 = b.fondateur(1).await;
    cent_envois(&b, &proposer(e, &[1]), &p1).await;
    cent_envois(&b, &consentir(e), &p1).await;
    assert_eq!(b.flux_de(e).await.len(), 2);
    assert_eq!(situation(&b, e).await, Some(SituationEntite::Constituee));
}

/// Joue `commande` pendant que le même message, envoyé en même temps, est traité en entier juste
/// après la `rang`-ième lecture. Le premier envoi rend alors l'accusé du second, marqué doublon.
async fn double_au_milieu(b: &Arc<Banc>, commande: &Value, e: &Emetteur, rang: usize) {
    let (b2, c2, e2) = (b.clone(), commande.clone(), e.clone());
    let rival = Arc::new(Mutex::new(None));
    let recu = rival.clone();
    b.magasin.intercaler(
        rang,
        Box::pin(async move {
            let r = b2.executer(&c2, &e2).await;
            *recu.lock().unwrap() = Some(r);
        }),
    );
    let a = b.executer(commande, e).await;
    assert!(!b.magasin.intercale_en_attente(), "lecture {rang} absente");
    let r = rival.lock().unwrap().take().unwrap().unwrap();
    assert!(a.is_ok(), "après la lecture {rang} : {a:?}");
    let a = a.unwrap();
    assert!(a.doublon);
    assert_eq!((a.fait_id, a.version), (r.fait_id, r.version));
}

// @edge — NFR-E04, SEC-011 : le même message traité en entier au milieu de lui-même, après chacune
// des deux premières lectures (entrées, messages traités), rend toujours l'accusé du fait, jamais un
// refus ni une panne. Le registre des messages se lit donc après les entrées : lu avant, un message
// que l'on vient d'accepter reviendrait `conflit_de_version`.
#[tokio::test]
async fn nfr_e04_meme_message_traite_entre_deux_lectures() {
    for rang in [1, 2] {
        let b = Arc::new(Banc::new());
        let e = id();
        let p1 = b.fondateur(1).await;
        double_au_milieu(&b, &proposer(e, &[1, 2]), &p1, rang).await;
        assert_eq!(b.magasin.ecritures(), (1, 1));
        double_au_milieu(&b, &consentir(e), &p1, rang).await;
        assert_eq!(b.magasin.ecritures(), (2, 2));
    }
}

// @edge — I-4, NFR-E04 : la même course sur un consentement sans effet (le fondateur a déjà
// consenti) : le message n'est marqué qu'une fois, et les deux envois rendent l'accusé du premier
// consentement, pas une panne.
#[tokio::test]
async fn course_sur_un_consentement_sans_effet() {
    for rang in [1, 2] {
        let b = Arc::new(Banc::new());
        let e = id();
        let p1 = b.fondateur(1).await;
        b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
        let premier = b.executer(&consentir(e), &p1).await.unwrap();
        let redite = consentir(e);
        double_au_milieu(&b, &redite, &p1, rang).await;
        assert_eq!(b.magasin.ecritures(), (2, 3));
        let rejouee = b.executer(&redite, &p1).await.unwrap();
        assert_eq!(rejouee.fait_id, premier.fait_id);
    }
}

// @edge — R-25 : deux propositions concurrentes du même identifiant, sous deux messages : une
// seule entité ; l'autre reçoit `conflit_de_version` sans rien écrire, et encore si elle est
// renvoyée (R-6).
#[tokio::test]
async fn r25_deux_propositions_concurrentes_du_meme_identifiant() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let (c1, c2) = (proposer(e, &[1]), proposer(e, &[2]));
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
    assert_eq!(b.magasin.ecritures(), (1, 1));
    let (refus, message, perdant, gagnant) = if r1.is_ok() {
        (r2, &c2, &p2, 1)
    } else {
        (r1, &c1, &p1, 2)
    };
    assert_eq!(refus.unwrap_err().code(), Some(CodeRefus::ConflitDeVersion));
    b.refusee(message, perdant, CodeRefus::ConflitDeVersion, "renvoyée")
        .await;
    let entite = b.service.entite(e).await.unwrap().unwrap();
    let cites: Vec<_> = entite
        .fondateurs()
        .iter()
        .map(|f| f.0.to_string())
        .collect();
    assert_eq!(cites, [personne(gagnant)]);
}

// @edge — R-25 : deux consentements concurrents lisent la même version ; l'un passe, l'autre reçoit
// `conflit_de_version` sans rien écrire ; renvoyé tel quel, il passe et l'entité est constituée.
#[tokio::test]
async fn r25_deux_consentements_concurrents_le_perdant_renvoie() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    let (c1, c2) = (consentir(e), consentir(e));
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
    assert_eq!(b.magasin.ecritures(), (2, 2));
    let (refus, message, perdant) = if r1.is_ok() {
        (r2, &c2, &p2)
    } else {
        (r1, &c1, &p1)
    };
    assert_eq!(refus.unwrap_err().code(), Some(CodeRefus::ConflitDeVersion));
    let a = b.executer(message, perdant).await.unwrap();
    assert_eq!((a.version.get(), a.doublon), (3, false));
    assert_eq!(situation(&b, e).await, Some(SituationEntite::Constituee));
    let v = b.verdict(e).await;
    assert!(matches!(v, Verdict::Intacte { entrees: 3, .. }), "{v:?}");
}

// @edge — deux constitutions concurrentes de deux identifiants : deux entités distinctes, chacune
// son flux, aucune ne gêne l'autre.
#[tokio::test]
async fn deux_constitutions_concurrentes_deux_entites() {
    let b = Banc::new();
    let (e1, e2) = (id(), id());
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let (c1, c2) = (proposer(e1, &[1]), proposer(e2, &[2]));
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert_eq!(
        (r1.unwrap().version.get(), r2.unwrap().version.get()),
        (1, 1)
    );
    b.executer(&consentir(e1), &p1).await.unwrap();
    assert_eq!(situation(&b, e1).await, Some(SituationEntite::Constituee));
    assert_eq!(
        situation(&b, e2).await,
        Some(SituationEntite::EnConstitution)
    );
}

// @negative — R-8 : consentir à une entité inconnue.
#[tokio::test]
async fn r8_consentement_a_une_entite_inconnue_refuse() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    b.refusee(&consentir(id()), &p1, CodeRefus::ObjetInconnu, "R-8")
        .await;
}

// @negative — R-9, I-4 : une personne non citée ne consent pas, même si c'est elle qui a
// proposé, même une fois l'entité constituée.
#[tokio::test]
async fn r9_consentement_d_une_personne_non_citee_refuse() {
    let b = Banc::new();
    let e = id();
    let (p1, proposant, tiers) = (
        b.fondateur(1).await,
        b.fondateur(8).await,
        b.fondateur(9).await,
    );
    b.executer(&proposer(e, &[1]), &proposant).await.unwrap();
    for (qui, cas) in [(&proposant, "R-9 proposant"), (&tiers, "R-9 tiers")] {
        b.refusee(&consentir(e), qui, CodeRefus::SansTitre, cas)
            .await;
    }
    b.executer(&consentir(e), &p1).await.unwrap();
    b.refusee(
        &consentir(e),
        &tiers,
        CodeRefus::SansTitre,
        "R-9 constituée",
    )
    .await;
}

// @negative — R-6 : la même proposition sous un autre message, sur une entité en constitution puis
// constituée.
#[tokio::test]
async fn r6_proposition_sur_une_entite_existante_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let charge = charge_proposer(e, &[1]);
    b.executer(&commande(PROPOSER, &charge), &p1).await.unwrap();
    let rejouee = commande(PROPOSER, &charge);
    b.refusee(&rejouee, &p1, CodeRefus::ConflitDeVersion, "R-6")
        .await;
    b.executer(&consentir(e), &p1).await.unwrap();
    b.refusee(&rejouee, &p1, CodeRefus::ConflitDeVersion, "R-6 constituée")
        .await;
}

// @negative — R-7 (I-5, QA-3 ; I-8) : une constitution bien formée au contrat mais incohérente.
#[tokio::test]
async fn r7_constitution_incoherente_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let base = charge_proposer(e, &[1, 2]);
    let mandat = |n: u32, m: &Value| json!({ "personne": personne(n), "mandat_id": m });
    let (qualites, organes) = (base["qualites"].clone(), base["organes"].clone());
    let m = base["administrateurs_initiaux"][0]["mandat_id"].clone();
    let autre = json!(id().to_string());
    for (cas, champ, valeur) in [
        (
            "administrateur hors des fondateurs",
            "administrateurs_initiaux",
            json!([mandat(3, &m)]),
        ),
        (
            "une qualité pour deux fondateurs",
            "qualites",
            json!([qualites[0]]),
        ),
        (
            "trois qualités pour deux fondateurs",
            "qualites",
            json!([qualites[0], qualites[1], autre]),
        ),
        (
            "qualité répétée",
            "qualites",
            json!([qualites[0], qualites[0]]),
        ),
        (
            "organe répété",
            "organes",
            json!({ "assemblee_generale": organes["assemblee_generale"],
                    "organe_administration": organes["assemblee_generale"] }),
        ),
        (
            "mandat répété",
            "administrateurs_initiaux",
            json!([mandat(1, &m), mandat(2, &m)]),
        ),
        (
            "même personne sous deux mandats",
            "administrateurs_initiaux",
            json!([mandat(1, &m), mandat(1, &autre)]),
        ),
    ] {
        let mut charge = base.clone();
        charge[champ] = valeur;
        b.refusee(
            &commande(PROPOSER, &charge),
            &p1,
            CodeRefus::SchemaInvalide,
            cas,
        )
        .await;
    }
    // `entite_id` repris pour un de ses objets (refusé, décision du PO du 2026-12-29).
    for chemin in [
        "/organes/assemblee_generale",
        "/organes/organe_administration",
        "/qualites/1",
        "/administrateurs_initiaux/0/mandat_id",
    ] {
        let mut charge = base.clone();
        *charge.pointer_mut(chemin).unwrap() = json!(e.to_string());
        b.refusee(
            &commande(PROPOSER, &charge),
            &p1,
            CodeRefus::SchemaInvalide,
            chemin,
        )
        .await;
    }
    // La même structure, cohérente, passe : chaque refus tient à sa seule faute.
    b.executer(&commande(PROPOSER, &base), &p1).await.unwrap();
}

// @security — SEC-021, R-5 : la concordance type ↔ charge est vérifiée par le cas d'usage. Une
// charge d'un autre type de l'entité, valide pour son propre type et recevable dans cet état, est
// refusée dans les deux sens ; une charge d'un autre module aussi.
#[tokio::test]
async fn sec_021_charge_d_un_autre_type_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let associe = json!({ "proposition_id": id().to_string(),
                          "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } });
    let proposition = commande(CONSENTIR, &charge_proposer(e, &[1]));
    b.refusee(
        &proposition,
        &p1,
        CodeRefus::SchemaInvalide,
        "proposer sous Consentir",
    )
    .await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    let consentement = commande(PROPOSER, &charge_consentir(e));
    b.refusee(
        &consentement,
        &p1,
        CodeRefus::SchemaInvalide,
        "consentir sous Proposer",
    )
    .await;
    b.refusee(
        &commande(PROPOSER, &associe),
        &p1,
        CodeRefus::SchemaInvalide,
        "charge de l'associé",
    )
    .await;
}

// @negative — R-5 : un fait soumis comme commande (`vocabulaire_incompatible`) ; une commande de
// l'entité que cette story ne sert pas encore, ou celle d'un autre module (`type_inconnu`).
#[tokio::test]
async fn r5_type_qui_n_est_pas_une_commande_servie_refuse() {
    let b = Banc::new();
    let e = id();
    let p1 = b
        .emetteur(1, Personne, &[CONSTITUER, "entite:enregistrer"])
        .await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    b.refusee(
        &commande("entite.entite.ConstitutionConsentie", &charge_consentir(e)),
        &p1,
        CodeRefus::VocabulaireIncompatible,
        "un fait",
    )
    .await;
    // E3.2 sert `ConstaterResultat`, témoin d'ici jusque-là ; E2.1 servira `RetirerMembre`.
    let retirer = json!({ "entite_id": e.to_string(), "decision_id": id().to_string(),
                          "titre": { "type": "mandat", "id": id().to_string() },
                          "qualite_id": id().to_string() });
    b.refusee(
        &commande("entite.entite.RetirerMembre", &retirer),
        &p1,
        CodeRefus::TypeInconnu,
        "une commande pas encore servie",
    )
    .await;
}

// @negative — R-5 : une version de type que le vocabulaire ne connaît pas → `type_inconnu`.
#[tokio::test]
async fn r5_version_inconnue_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    for (mut c, cas) in [(proposer(id(), &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
        c["version"] = json!(2);
        b.refusee(&c, &p1, CodeRefus::TypeInconnu, cas).await;
        c["version"] = json!(1);
        b.executer(&c, &p1).await.unwrap();
    }
}

// @security — SEC-014, SEC-001 (architecture § 3 : droits, puis idempotence) : un message déjà
// accepté, rejoué sous un jeton d'agent, sans la portée ou expiré, est refusé comme s'il était
// neuf ; l'accusé d'origine ne se rend qu'à un jeton qui a les droits.
#[tokio::test]
async fn sec_014_message_deja_accepte_rejoue_sans_droits_refuse() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let agent = b.emetteur(1, Agent, &[CONSTITUER]).await;
    let sans_portee = b.emetteur(1, Personne, &["entite:voter"]).await;
    let expire = b
        .emetteur_retouche(1, Personne, &[CONSTITUER], |h| h.expire_le = maintenant())
        .await;
    for c in [proposer(e, &[1]), consentir(e)] {
        b.executer(&c, &p1).await.unwrap();
        for (qui, code, cas) in [
            (&agent, CodeRefus::ActeurNonHumain, "rejeu, agent"),
            (&sans_portee, CodeRefus::HorsPortee, "rejeu, sans portée"),
            (&expire, CodeRefus::JetonExpire, "rejeu, expiré"),
        ] {
            b.refusee(&c, qui, code, cas).await;
        }
        assert!(b.executer(&c, &p1).await.unwrap().doublon);
    }
}

// @security — SEC-014 (architecture § 3 : droits, puis domaine) : sans la portée, une commande que
// le domaine refuserait aussi rend `hors_portee` : le refus n'apprend ni si l'entité existe, ni qui
// en est fondateur.
#[tokio::test]
async fn sec_014_sans_portee_le_refus_ne_dit_rien_de_l_entite() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    let cite = b.emetteur(1, Personne, &["entite:voter"]).await;
    let tiers = b.emetteur(9, Personne, &["entite:voter"]).await;
    for (qui, c, cas) in [
        (&cite, consentir(id()), "entité inconnue"),
        (&cite, proposer(e, &[1]), "entité existante"),
        (&tiers, consentir(e), "non cité"),
    ] {
        b.refusee(&c, qui, CodeRefus::HorsPortee, cas).await;
    }
}

// @security — SEC-014, NFR-E01, R-4 : un agent ou un service, porteur de la portée et sous
// l'identifiant même d'un fondateur cité, ne propose ni ne consent ; refusé `acteur_non_humain` par
// l'habilitation du noyau, dont l'exigence vient de la table des actes.
#[tokio::test]
async fn sec_014_agent_et_service_refuses_sur_les_deux_commandes() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    for nature in [Agent, Service] {
        let machine = b.emetteur(1, nature, &[CONSTITUER]).await;
        for (c, cas) in [(proposer(id(), &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
            b.refusee(
                &c,
                &machine,
                CodeRefus::ActeurNonHumain,
                &format!("{nature:?} {cas}"),
            )
            .await;
        }
    }
}

// @security — SEC-014, R-2, C-4 : sans portée, ou porteur d'une autre portée seulement, fût-elle de
// l'entité ou d'un autre module, un fondateur cité ne propose ni ne consent.
#[tokio::test]
async fn r2_jeton_sans_la_portee_de_l_acte_refuse() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    for portees in [
        &[][..],
        &["entite:voter"],
        &["entite:proposer", "entite:constater", "entite:enregistrer"],
        &["associe.rfc.consentir"],
    ] {
        let q = b.emetteur(1, Personne, portees).await;
        for (c, cas) in [(proposer(id(), &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
            b.refusee(&c, &q, CodeRefus::HorsPortee, &format!("{portees:?} {cas}"))
                .await;
        }
    }
}

// @security — SEC-001, NFR-E02, R-1 : jeton expiré, révoqué (sujet ou session), ou sans habilitation
// déposée ; refus typé qui ne dit ni le `jti` ni l'acteur (vérifié par le banc). Le jeton d'un
// autre royaume est refusé avant l'aiguillage (`kongruenz-keycloak`,
// `algorithmes_refuses_et_autre_royaume`).
#[tokio::test]
async fn nfr_e02_jeton_expire_revoque_ou_absent_refuse() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1, 2, 3]), &p1).await.unwrap();

    let expire = b
        .emetteur_retouche(1, Personne, &[CONSTITUER], |h| h.expire_le = maintenant())
        .await;
    let (sujet, session) = (b.fondateur(2).await, b.fondateur(3).await);
    let borne = OccurredAt(maintenant().0 + Duration::seconds(1));
    for d in [
        Deconnexion::new(Some(ActeurId::try_from(personne(2)).unwrap()), None, borne),
        Deconnexion::new(
            None,
            Some(SessionId::try_from("sid-fictif-3").unwrap()),
            borne,
        ),
    ] {
        b.revocations.revoquer(d.unwrap()).await.unwrap();
    }
    let mut absent = p1.clone();
    absent.jeton_id = kongruenz_kernel::enveloppe::JetonId::try_from("jti-fictif-perdu").unwrap();

    for (qui, code, cas) in [
        (&expire, CodeRefus::JetonExpire, "expiré"),
        (&sujet, CodeRefus::JetonRevoque, "sujet révoqué"),
        (&session, CodeRefus::JetonRevoque, "session révoquée"),
        (&absent, CodeRefus::JetonAbsent, "sans habilitation"),
    ] {
        b.refusee(&consentir(e), qui, code, cas).await;
        b.refusee(&proposer(id(), &[1]), qui, code, cas).await;
    }
    // Le jeton valide du premier fondateur sert encore.
    b.executer(&consentir(e), &p1).await.unwrap();
}

// @negative @security — SEC-017, R-3, NFR-E02 : un jeton de niveau inférieur au niveau requis.
#[tokio::test]
async fn r3_niveau_du_jeton_insuffisant_refuse() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    let strict = b.service_exigeant(2);
    let faible = b
        .emetteur_retouche(1, Personne, &[CONSTITUER], |h| h.niveau = Niveau(1))
        .await;
    for c in [proposer(id(), &[1]), consentir(e)] {
        b.refusee_par(&strict, &c, &faible, CodeRefus::NiveauInsuffisant, "R-3")
            .await;
    }
    b.executer_par(&strict, &consentir(e), &p1).await.unwrap();
}

// @security — SEC-017, R-3, FR-E20, architecture § 2.6 : le plafond passé au noyau est celui de l'entité, le
// plafond proposé pour les actes de constitution, relu de l'agrégat au consentement. Sous un niveau
// requis de 2, un jeton de niveau 2 ne suffit pas dans une entité au plafond 1 ; il suffit au
// plafond 2.
#[tokio::test]
async fn r3_plafond_de_l_entite_relu_de_l_agregat() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let strict = b.service_exigeant(2);
    let au_plafond = |e: Uuid, n: u8| {
        let mut c = proposer(e, &[1]);
        c["charge"]["plafond"] = json!(n);
        c
    };
    let basse = id();
    b.refusee_par(
        &strict,
        &au_plafond(basse, 1),
        &p1,
        CodeRefus::NiveauInsuffisant,
        "plafond proposé",
    )
    .await;
    // Proposée quand le niveau requis était 1 ; le consentement ne porte pas de plafond.
    b.executer(&au_plafond(basse, 1), &p1).await.unwrap();
    b.refusee_par(
        &strict,
        &consentir(basse),
        &p1,
        CodeRefus::NiveauInsuffisant,
        "plafond relu",
    )
    .await;
    let haute = id();
    for c in [au_plafond(haute, 2), consentir(haute)] {
        b.executer_par(&strict, &c, &p1).await.unwrap();
    }
}

// @security — SEC-017, R-3, FR-E20 : le plafond du rôle compte aussi. Sous un rôle plafonné à 1 et
// un niveau requis de 2, un jeton de niveau 2 ne suffit pas, même dans une entité au plafond 3.
#[tokio::test]
async fn r3_plafond_du_role_applique() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    let plafonne = b.service_sous(Politique {
        niveau_requis: Niveau(2),
        plafond_role: Niveau(1),
    });
    for (c, cas) in [(proposer(id(), &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
        b.refusee_par(&plafonne, &c, &p1, CodeRefus::NiveauInsuffisant, cas)
            .await;
    }
    let strict = b.service_exigeant(2);
    b.executer_par(&strict, &consentir(e), &p1).await.unwrap();
}

// @security — SEC-004, NFR-E03, R-26 : signataire coupé, chaque commande est refusée sans entrée partielle ni
// message marqué ; rétabli, le même message passe et la chaîne est intacte.
#[tokio::test]
async fn r26_signataire_indisponible_rien_d_ecrit() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    for c in [proposer(e, &[1]), consentir(e)] {
        b.signataire.coupe.store(true, Ordering::SeqCst);
        b.refusee(&c, &p1, CodeRefus::SignataireIndisponible, "R-26")
            .await;
        b.signataire.coupe.store(false, Ordering::SeqCst);
        assert!(!b.executer(&c, &p1).await.unwrap().doublon);
    }
    let v = b.verdict(e).await;
    assert!(matches!(v, Verdict::Intacte { entrees: 2, .. }), "{v:?}");
}

// @negative — I-2 : un fait validement signé et chaîné au flux d'une entité, mais dont la charge
// nomme une autre entité, rend la chaîne illisible : l'entité ne se lit plus et n'accepte plus rien.
// C'est une panne, pas un refus : aucun code.
#[tokio::test]
async fn i2_fait_d_une_autre_entite_rend_le_flux_illisible() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    b.pousser(
        e,
        contrat::TypeMessage::EntiteConstitutionConsentie,
        charge_consentir(id()),
        2,
    )
    .await;
    let avant = b.magasin.ecritures();
    assert_eq!(
        b.service.entite(e).await,
        Err(ErreurCommande::ChaineIllisible)
    );
    assert_eq!(
        b.executer(&consentir(e), &p1).await,
        Err(ErreurCommande::ChaineIllisible)
    );
    assert_eq!(ErreurCommande::ChaineIllisible.code(), None);
    assert_eq!(b.magasin.ecritures(), avant);
}

/// Révoque la session de l'acteur `n`.
async fn revoquer_session(b: &Banc, n: u32) {
    fermer_session(&b.revocations, n).await;
}

async fn fermer_session(revocations: &RevocationsMemoire, n: u32) {
    let borne = OccurredAt(maintenant().0 + Duration::seconds(1));
    let sid = SessionId::try_from(format!("sid-fictif-{n}")).unwrap();
    revocations
        .revoquer(Deconnexion::new(None, Some(sid), borne).unwrap())
        .await
        .unwrap();
}

// @security — SEC-014, SEC-001 : les droits se jugent avant la lecture du flux. Sur une entité dont
// le flux est illisible, un porteur sans droit reçoit le même refus qu'ailleurs, jamais la panne :
// il n'apprend rien de l'état du flux. Seul le porteur habilité la voit.
#[tokio::test]
async fn sec_014_sans_droits_un_flux_illisible_ne_se_voit_pas() {
    let b = Banc::new();
    let e = id();
    b.pousser(
        e,
        contrat::TypeMessage::EntiteConstitutionConsentie,
        charge_consentir(e),
        1,
    )
    .await;
    let p1 = b.fondateur(1).await;
    let sans_portee = b.emetteur(1, Personne, &[]).await;
    let agent = b.emetteur(4, Agent, &[CONSTITUER]).await;
    let expire = b
        .emetteur_retouche(1, Personne, &[CONSTITUER], |h| h.expire_le = maintenant())
        .await;
    let revoque = b.fondateur(2).await;
    revoquer_session(&b, 2).await;
    for (c, acte) in [(proposer(e, &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
        assert_eq!(
            b.executer(&c, &p1).await,
            Err(ErreurCommande::ChaineIllisible),
            "{acte}"
        );
        for (qui, code) in [
            (&sans_portee, CodeRefus::HorsPortee),
            (&agent, CodeRefus::ActeurNonHumain),
            (&expire, CodeRefus::JetonExpire),
            (&revoque, CodeRefus::JetonRevoque),
        ] {
            b.refusee(&c, qui, code, acte).await;
        }
    }
}

// @security — SEC-001, SEC-017 : un jeton révoqué rend `jeton_revoque` quel que soit le plafond de
// l'entité, proposé ou relu ; un plafond trop bas ne masque pas la révocation.
#[tokio::test]
async fn sec_001_jeton_revoque_dit_revoque_quel_que_soit_le_plafond() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let revoque = b.fondateur(2).await;
    revoquer_session(&b, 2).await;
    let strict = b.service_exigeant(2);
    for plafond in 1..=3 {
        let e = id();
        let mut c = proposer(e, &[1, 2]);
        c["charge"]["plafond"] = json!(plafond);
        for (commande, cas) in [(&c, PROPOSER), (&consentir(e), CONSENTIR)] {
            b.refusee_par(&strict, commande, &revoque, CodeRefus::JetonRevoque, cas)
                .await;
            if cas == PROPOSER {
                b.executer(&c, &p1).await.unwrap();
            }
        }
    }
}

// @security — SEC-014, SEC-017 : les droits se jugent avant la lecture elle-même, et pas seulement
// avant le repli. Quand le magasin ne sait pas lire le flux, seul le porteur habilité voit la panne ;
// un rôle au plafond trop bas reçoit son refus, comme un jeton sans portée.
#[tokio::test]
async fn sec_014_droits_juges_avant_que_le_magasin_lise() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let sans_portee = b.emetteur(1, Personne, &[]).await;
    let plafonne = b.service_sous(Politique {
        niveau_requis: Niveau(2),
        plafond_role: Niveau(1),
    });
    b.magasin.illisible.store(true, Ordering::SeqCst);
    for (c, acte) in [(proposer(e, &[1]), PROPOSER), (consentir(e), CONSENTIR)] {
        assert_eq!(
            b.executer(&c, &p1).await,
            Err(ErreurCommande::ChaineIllisible),
            "{acte}"
        );
        b.refusee(&c, &sans_portee, CodeRefus::HorsPortee, acte)
            .await;
        b.refusee_par(&plafonne, &c, &p1, CodeRefus::NiveauInsuffisant, acte)
            .await;
    }
}

// @security — SEC-001 : une session fermée pendant la lecture du flux est refusée. Les révocations
// se relisent au second jugement : la commande n'écrit rien.
#[tokio::test]
async fn sec_001_session_revoquee_pendant_la_lecture_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    b.executer(&proposer(e, &[1]), &p1).await.unwrap();
    for (n, c, acte) in [
        (2, proposer(id(), &[2]), PROPOSER),
        (1, consentir(e), CONSENTIR),
    ] {
        let qui = b.fondateur(n).await;
        let revocations = b.revocations.clone();
        b.magasin.intercaler(
            1,
            Box::pin(async move { fermer_session(&revocations, n).await }),
        );
        b.refusee(&c, &qui, CodeRefus::JetonRevoque, acte).await;
        assert!(!b.magasin.intercale_en_attente(), "{acte} : aucune lecture");
    }
}

// @security — SEC-014, SEC-017, architecture § 3 : l'idempotence se lit après le second jugement. Un
// message accepté, rejoué quand le niveau requis dépasse le plafond de l'entité, est refusé : son
// accusé ne se rend pas.
#[tokio::test]
async fn sec_017_rejeu_sous_un_plafond_devenu_trop_bas_refuse() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let mut c = proposer(id(), &[1]);
    c["charge"]["plafond"] = json!(1);
    b.executer(&c, &p1).await.unwrap();
    let strict = b.service_exigeant(2);
    b.refusee_par(&strict, &c, &p1, CodeRefus::NiveauInsuffisant, "rejeu")
        .await;
    assert!(b.executer(&c, &p1).await.unwrap().doublon);
}

// @security — SEC-021 : au repli aussi, le type du fait et sa charge concordent. Un fait signé et
// chaîné, de la bonne entité, dont la charge est celle de l'autre type, rend la chaîne illisible.
#[tokio::test]
async fn sec_021_fait_dont_la_charge_est_d_un_autre_type_illisible() {
    use contrat::TypeMessage as T;
    let (b, e, f) = (Banc::new(), id(), id());
    b.pousser(
        e,
        T::EntiteConstitutionConsentie,
        charge_proposer(e, &[1]),
        1,
    )
    .await;
    b.pousser(
        f,
        T::EntiteConstitutionProposee,
        charge_proposer(f, &[1]),
        1,
    )
    .await;
    assert_eq!(
        situation(&b, f).await,
        Some(SituationEntite::EnConstitution)
    );
    b.pousser(f, T::EntiteConstitutionProposee, charge_consentir(f), 1)
        .await;
    for x in [e, f] {
        assert_eq!(
            b.service.entite(x).await,
            Err(ErreurCommande::ChaineIllisible)
        );
    }
}

// @edge — table des refus : chaque refus du domaine a son code du contrat ; une panne n'en a pas.
#[test]
fn chaque_refus_du_domaine_a_son_code() {
    use entite_domain::ErreurDomaine as D;
    for (e, code) in [
        (D::NatureNonAdmise, CodeRefus::NatureNonAdmise),
        (D::ObjetInconnu, CodeRefus::ObjetInconnu),
        (D::ObjetExistant, CodeRefus::ConflitDeVersion),
        (D::SansTitre, CodeRefus::SansTitre),
        (D::ConstitutionIncoherente, CodeRefus::SchemaInvalide),
    ] {
        assert_eq!(ErreurCommande::Domaine(e).code(), Some(code), "{e:?}");
    }
    assert_eq!(ErreurCommande::Magasin.code(), None);
}
