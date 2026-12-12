//! Story 3.1 : projection et lecture (FR-020, FR-004).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use associe_application::JournalAudit;
use associe_application::lecture::{Projection, RefusProjection};
use commun::*;
use kongruenz_contrat::{Etat, FluxType, PageFaits, ResultatChaine};
use kongruenz_kernel::audit::RaisonRupture;
use kongruenz_kernel::enveloppe::NatureActeur;
use std::sync::Arc;

// @happy — un fait audité apparaît dans la vue avec son état ; la chaîne est intacte.
#[tokio::test]
async fn fait_visible_avec_son_etat_chaine_intacte() {
    let b = Banc::avec_vue();
    let p = id();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(consentir(id(), p), &a1).await.unwrap();
    let page = b.lecture.page_faits(None, None).await.unwrap();
    let faits: Vec<_> = Vec::from(page.faits.clone());
    assert_eq!(faits.len(), 2);
    assert_eq!(faits[0].etat, Etat::Ouverte);
    assert_eq!(faits[1].etat, Etat::Consentie);
    assert_eq!(faits[1].flux_type, FluxType::Rfc);
    assert_eq!(faits[1].flux_id.as_str(), p.to_string());
    assert_eq!(page.chaine.resultat, ResultatChaine::Intacte);
    assert_eq!(page.suivant, None);
    valider_page(&serde_json::to_value(&page).unwrap());
    let v = b.lecture.verifier_flux(FluxType::Rfc, p).await.unwrap();
    assert_eq!(v.resultat, ResultatChaine::Intacte);
    assert_eq!(v.entrees, 2);
}

// @edge — projection vide ; flux sans entrée : chaîne vide, intacte.
#[tokio::test]
async fn projection_vide() {
    let b = Banc::avec_vue();
    let page = b.lecture.page_faits(None, None).await.unwrap();
    assert!(Vec::from(page.faits.clone()).is_empty());
    assert_eq!(page.chaine.resultat, ResultatChaine::Intacte);
    valider_page(&serde_json::to_value(&page).unwrap());
    let v = b
        .lecture
        .verifier_flux(FluxType::Conflit, id())
        .await
        .unwrap();
    assert_eq!((v.resultat, v.entrees), (ResultatChaine::Intacte, 0));
}

// @edge — pagination à la borne 200 : 201 faits, une page de 200 et `suivant`, puis le reste ;
// une limite hors de 1..=200 est refusée.
#[tokio::test]
async fn pagination_a_la_borne_200() {
    let b = Banc::avec_vue();
    let p = id();
    let a = b.emetteur(0, NatureActeur::Personne).await;
    b.executer(proposer(id(), p), &a).await.unwrap();
    for n in 1..=200 {
        let e = b.emetteur(n, NatureActeur::Personne).await;
        b.executer(consentir(id(), p), &e).await.unwrap();
    }
    let page = b.lecture.page_faits(None, Some(200)).await.unwrap();
    assert_eq!(Vec::from(page.faits.clone()).len(), 200);
    assert_eq!(page.suivant, Some(200));
    valider_page(&serde_json::to_value(&page).unwrap());
    let reste = b.lecture.page_faits(Some(200), Some(200)).await.unwrap();
    let reste_faits = Vec::from(reste.faits);
    assert_eq!(reste_faits.len(), 1);
    assert_eq!(reste_faits[0].sequence, 201);
    assert_eq!(reste.suivant, None);
    for hors in [0, 201] {
        assert_eq!(
            b.lecture
                .page_faits(None, Some(hors))
                .await
                .unwrap_err()
                .code(),
            Some(kongruenz_contrat::CodeRefus::SchemaInvalide)
        );
    }
}

// @edge — une retouche en base : la vérification du flux rend `rompue`, avec la version et la
// raison ; la page de faits affiche la chaîne `rompue`.
#[tokio::test]
async fn chaine_rompue_affichee_rompue() {
    let b = Banc::avec_vue();
    let p = id();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(objecter(id(), p, "doctrine"), &a1)
        .await
        .unwrap();
    assert!(b.journal.retoucher_en_base(2, |e| e.charge[0] ^= 0x01));
    let v = b.lecture.verifier_flux(FluxType::Rfc, p).await.unwrap();
    assert_eq!(v.resultat, ResultatChaine::Rompue);
    let rupture = v.rupture.unwrap();
    assert_eq!(rupture.version.get(), 2);
    assert_eq!(rupture.raison, RaisonRupture::Charge.into());
    let page = b.lecture.page_faits(None, None).await.unwrap();
    assert_eq!(page.chaine.resultat, ResultatChaine::Rompue);
}

// @happy — la projection se reconstruit depuis le journal, à l'identique.
#[tokio::test]
async fn la_projection_se_reconstruit_depuis_le_journal() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let (p, c) = (id(), id());
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(signaler(id(), c), &a1).await.unwrap();
    b.executer(decider(id(), c), &a1).await.unwrap();
    b.executer(objecter(id(), p, "alterite"), &a1)
        .await
        .unwrap();
    let vivante = b.projection.faits(0, 200);
    let source = b.signataire.clone();
    let neuve = Projection::new(Arc::new(move || source.trousseau()));
    neuve.reconstruire(b.journal.as_ref()).await.unwrap();
    assert_eq!(neuve.faits(0, 200), vivante);
    assert_eq!(neuve.refus(), 0);
    let etats: Vec<Etat> = vivante.0.iter().map(|f| f.etat).collect();
    assert_eq!(
        etats,
        [
            Etat::Ouverte,
            Etat::ConflitEnAttenteDeDecision,
            Etat::ConflitEscalade,
            Etat::Objectee
        ]
    );
}

// @edge — couper la vue ne change rien aux commandes : mêmes accusés, même journal.
#[tokio::test]
async fn couper_la_vue_ne_change_rien_aux_commandes() {
    let avec = Banc::avec_vue();
    let sans = Banc::new();
    let (p, m1, m2) = (id(), id(), id());
    let mut versions = Vec::new();
    for b in [&avec, &sans] {
        let a = b.emetteur(1, NatureActeur::Personne).await;
        let r1 = b.executer(proposer(m1, p), &a).await.unwrap();
        let r2 = b.executer(consentir(m2, p), &a).await.unwrap();
        versions.push((
            r1.version,
            r2.version,
            r1.doublon,
            r2.doublon,
            b.journal.len(),
        ));
    }
    assert_eq!(versions[0], versions[1]);
    assert!(sans.projection.faits(0, 200).0.is_empty());
}

// @security — la projection n'applique aucun fait dont la signature ne vérifie pas, ni un fait
// retouché ; elle compte chaque refus (DoD-2, SEC-012).
#[tokio::test]
async fn la_projection_refuse_un_fait_non_verifie() {
    let b = Banc::new();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    let mut e = b.journal.charger(&flux_rfc(p)).await.unwrap().remove(0);
    let vue = &b.projection;
    // Signature d'une autre clé (un autre signataire, inconnu du trousseau).
    let mut faux = e.clone();
    faux.signature.octets[0] ^= 0xff;
    assert_eq!(vue.appliquer(1, &faux), Err(RefusProjection::Signature));
    // Un champ couvert retouché sans recalcul.
    let mut retouche = e.clone();
    retouche.hash_precedent.0[0] ^= 0x01;
    assert_eq!(vue.appliquer(1, &retouche), Err(RefusProjection::Entree));
    // Une charge retouchée.
    e.charge[0] ^= 0x01;
    assert_eq!(vue.appliquer(1, &e), Err(RefusProjection::Charge));
    assert_eq!(vue.refus(), 3);
    assert!(vue.faits(0, 200).0.is_empty());
}

// @security — la vue ne contient ni sujet, ni `jti`, ni charge : jugée par le schéma fermé et
// par la recherche des valeurs semées.
#[tokio::test]
async fn la_vue_ne_contient_ni_sujet_ni_jti_ni_charge() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(7, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(objecter(id(), p, "reversibilite"), &a1)
        .await
        .unwrap();
    let page: PageFaits = b.lecture.page_faits(None, None).await.unwrap();
    let json = serde_json::to_value(&page).unwrap();
    valider_page(&json);
    let texte = json.to_string();
    for seme in [
        a1.acteur.to_string(),
        a1.jeton_id.to_string(),
        "doctrine-fictive-1".to_owned(),
        "doctrine-fictive-2".to_owned(),
        "reversibilite".to_owned(),
        "4bf92f3577b34da6a3ce929d0e0e4736".to_owned(),
    ] {
        assert!(!texte.contains(&seme), "la vue laisse voir {seme}");
    }
}

// @edge — story L.1 (attente-l1 L1-6) : le flux `deploiement.demande` est au contrat ; sans cas
// d'usage, rien n'y est écrit, et sa vérification rend une chaîne vide, intacte, au contrat.
#[tokio::test]
async fn flux_de_deploiement_vide_et_intact() {
    let b = Banc::avec_vue();
    let d = id();
    let v = b
        .lecture
        .verifier_flux(FluxType::DeploiementDemande, d)
        .await
        .unwrap();
    assert_eq!((v.resultat, v.entrees), (ResultatChaine::Intacte, 0));
    assert_eq!(v.flux_type, FluxType::DeploiementDemande);
    assert_eq!(
        serde_json::to_value(&v).unwrap()["flux_type"],
        "deploiement.demande"
    );
}
