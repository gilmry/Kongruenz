//! Documentation vivante (story T.1, PRD § 9) : les cinq flux critiques de
//! `docs/vivante/flux-critiques.feature`, chacun prouvé ici de bout en bout sur les cas d'usage
//! (adaptateurs en mémoire, signataire local, données fictives). Chaque test affirme tous les
//! « Alors » et « Et » de son scénario. La story 4.5 les rejouera contre le binaire déployé.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use associe_application::{Emetteur, JournalAudit};
use commun::*;
use kongruenz_contrat::{CodeRefus, Etat, FluxType, ResultatChaine, TypeMessage};
use kongruenz_kernel::audit::RaisonRupture;
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, MessageId, NatureActeur, Role};
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::OccurredAt;

/// Le dernier fait de la vue.
async fn dernier_fait(b: &Banc) -> kongruenz_contrat::Fait {
    let page = b.lecture.page_faits(None, Some(200)).await.unwrap();
    Vec::from(page.faits).pop().unwrap()
}

// Flux 1 — Proposer, consentir, voir la chaîne vérifiée et le fait dans la vue.
#[tokio::test]
async fn flux_1_proposer_consentir_chaine_intacte_fait_visible() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let a2 = b.emetteur(2, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(consentir(id(), p), &a2).await.unwrap();
    // Chaque commande laisse une entrée d'audit chaînée et signée.
    let entrees = b.journal.charger(&flux_rfc(p)).await.unwrap();
    assert_eq!(entrees.len(), 2);
    assert_eq!(entrees[1].hash_precedent, entrees[0].hash_entree);
    let trousseau = b.signataire.trousseau();
    for e in &entrees {
        assert_eq!(trousseau.verifier(&e.hash_entree, &e.signature), Ok(()));
    }
    // Le rejeu de la chaîne du flux rend « intacte ».
    let v = b.lecture.verifier_flux(FluxType::Rfc, p).await.unwrap();
    assert_eq!((v.resultat, v.entrees), (ResultatChaine::Intacte, 2));
    // La vue rend un fait d'état « consentie ».
    let f = dernier_fait(&b).await;
    assert_eq!(f.etat, Etat::Consentie);
    assert_eq!(f.flux_id.as_str(), p.to_string());
}

// Flux 2 — Signaler un conflit, attendre une décision humaine nommée, escalader.
#[tokio::test]
async fn flux_2_signaler_attendre_decider_escalader() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let a2 = b.emetteur(2, NatureActeur::Personne).await;
    let agent = b.emetteur(9, NatureActeur::Agent).await;
    // Étant donné une proposition ouverte.
    b.executer(proposer(id(), id()), &a1).await.unwrap();
    // Quand un associé signale un conflit.
    let c = id();
    b.executer(signaler(id(), c), &a1).await.unwrap();
    // Alors la vue rend un fait d'état « conflit_en_attente_de_decision ».
    assert_eq!(
        dernier_fait(&b).await.etat,
        Etat::ConflitEnAttenteDeDecision
    );
    // Et aucune escalade n'a lieu sans décision d'un humain nommé : ni fait d'escalade, ni
    // proposition qui cite le conflit, ni décision d'un agent.
    assert!(!b.service.conflit(c).await.unwrap().unwrap().est_escalade());
    assert_eq!(
        code(b.executer(proposer_citant(id(), id(), c), &a1).await),
        Some(CodeRefus::ConflitNonEscalade)
    );
    assert_eq!(
        code(b.executer(decider(id(), c), &agent).await),
        Some(CodeRefus::ActeurNonHumain)
    );
    assert_eq!(b.journal.charger(&flux_conflit(c)).await.unwrap().len(), 1);
    // Quand un associé habilité décide l'escalade.
    let m = id();
    b.executer(decider(m, c), &a2).await.unwrap();
    // Alors la vue rend « conflit_escalade » et le fait cite la décision.
    let f = dernier_fait(&b).await;
    assert_eq!(f.etat, Etat::ConflitEscalade);
    assert_eq!(f.type_message, TypeMessage::ConflitEscaladeDecidee);
    let entrees = b.journal.charger(&flux_conflit(c)).await.unwrap();
    let decision = &entrees[1].enveloppe;
    assert_eq!(decision.cause(), Some(MessageId(m)));
    assert_eq!(decision.acteur(), &a2.acteur);
    assert_eq!(decision.role(), &a2.role);
}

// Flux 3 — Une retouche en base rompt la chaîne.
#[tokio::test]
async fn flux_3_retouche_en_base_rompt_la_chaine() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    // Étant donné une chaîne d'audit intacte de trois entrées.
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.executer(consentir(id(), p), &a1).await.unwrap();
    b.executer(objecter(id(), p, "doctrine"), &a1)
        .await
        .unwrap();
    let v = b.lecture.verifier_flux(FluxType::Rfc, p).await.unwrap();
    assert_eq!((v.resultat, v.entrees), (ResultatChaine::Intacte, 3));
    // Quand une entrée est retouchée directement en base.
    assert!(b.journal.retoucher_en_base(2, |e| e.charge[0] ^= 0x01));
    // Alors le rejeu rend « rompue » avec la version et la raison de la rupture.
    let v = b.lecture.verifier_flux(FluxType::Rfc, p).await.unwrap();
    assert_eq!(v.resultat, ResultatChaine::Rompue);
    let r = v.rupture.unwrap();
    assert_eq!(r.version.get(), 2);
    assert_eq!(r.raison, RaisonRupture::Charge.into());
    assert_eq!(
        b.lecture
            .page_faits(None, None)
            .await
            .unwrap()
            .chaine
            .resultat,
        ResultatChaine::Rompue
    );
}

// Flux 4 — Jeton expiré, hors portée ou d'agent : refus.
#[tokio::test]
async fn flux_4_jeton_expire_hors_portee_ou_agent_refuse() {
    let b = Banc::avec_vue();
    let p = id();
    // Jeton expiré : son habilitation expire à l'instant du traitement.
    let expire = Emetteur {
        acteur: ActeurId::try_from("sujet-fictif-3").unwrap(),
        nature: NatureActeur::Personne,
        role: Role::try_from("associe").unwrap(),
        jeton_id: JetonId::try_from("jti-fictif-expire").unwrap(),
    };
    b.habilitations
        .deposer(
            expire.jeton_id.clone(),
            Habilitation {
                sujet: expire.acteur.clone(),
                nature_acteur: NatureActeur::Personne,
                role: expire.role.clone(),
                portees: PORTEES
                    .iter()
                    .map(|x| Portee::try_from(*x).unwrap())
                    .collect(),
                niveau: Niveau(2),
                expire_le: OccurredAt(b.maintenant.0),
                emis_le: OccurredAt(b.maintenant.0 - chrono::Duration::seconds(300)),
                session: None,
            },
        )
        .await
        .unwrap();
    let hors_portee = b
        .emetteur_avec(4, NatureActeur::Personne, &["associe.rfc.consentir"])
        .await;
    let agent = b.emetteur(9, NatureActeur::Agent).await;
    // Étant donné une commande valide, quand elle arrive avec chacun de ces jetons.
    for (emetteur, attendu) in [
        (&expire, CodeRefus::JetonExpire),
        (&hors_portee, CodeRefus::HorsPortee),
        (&agent, CodeRefus::ActeurNonHumain),
    ] {
        let e = b.executer(proposer(id(), p), emetteur).await.unwrap_err();
        // Alors elle est refusée avec un code de refus, sans écho de la charge.
        assert_eq!(e.code(), Some(attendu));
        let texte = format!("{e:?} {e}");
        for seme in [
            p.to_string(),
            "doctrine-fictive-1".to_owned(),
            emetteur.jeton_id.to_string(),
            emetteur.acteur.to_string(),
        ] {
            assert!(!texte.contains(&seme), "écho de {seme}");
        }
    }
    // Et aucune entrée d'audit n'est écrite.
    assert!(b.journal.is_empty());
    assert!(b.projection.faits(0, 200).0.is_empty());
}

// Flux 5 — Un doublon ne produit qu'un seul effet.
#[tokio::test]
async fn flux_5_doublon_un_seul_effet() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let a2 = b.emetteur(2, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    // Étant donné une commande déjà traitée.
    let m = id();
    let premier = b.executer(consentir(m, p), &a2).await.unwrap();
    assert!(!premier.doublon);
    // Quand le même message revient, en double, puis en retard (après un autre fait).
    let double = b.executer(consentir(m, p), &a2).await.unwrap();
    b.executer(objecter(id(), p, "alterite"), &a1)
        .await
        .unwrap();
    let retard = b.executer(consentir(m, p), &a2).await.unwrap();
    // Alors l'accusé signale le doublon.
    for r in [&double, &retard] {
        assert!(r.doublon);
        assert_eq!(r.fait_id, premier.fait_id);
        assert_eq!(r.version, premier.version);
    }
    // Et la chaîne ne compte qu'une seule entrée pour ce message.
    let entrees = b.journal.charger(&flux_rfc(p)).await.unwrap();
    let causees = entrees
        .iter()
        .filter(|e| e.enveloppe.cause() == Some(MessageId(m)))
        .count();
    assert_eq!(causees, 1);
    assert_eq!(entrees.len(), 3);
}
