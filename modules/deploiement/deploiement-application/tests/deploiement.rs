//! Cas d'usage du déploiement consenti (ADR-019, story L.2), sur les adaptateurs en mémoire du
//! noyau : chaque règle de la table des actes, ses refus, et le circuit complet.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use commun::{
    Banc, autoriser, autoriser_avec, commande, constater_application, constater_echec, demander, id,
};
use deploiement_application::{ErreurCommande, flux};
use deploiement_domain::{ErreurDomaine, EtatDemande};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::Verdict;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use kongruenz_kernel::habilitation::ErreurHabilitation;
use serde_json::json;

const DEMANDER: &str = "deploiement:demander";
const PRODUCTION: &str = "deploiement:autoriser:production";
const DEV: &str = "deploiement:autoriser:dev";
const RENDRE_COMPTE: &str = "deploiement:rendre-compte";

// @happy — le circuit d'ADR-019 : un agent demande (proposition), une personne nommée autorise,
// l'exécutant constate l'application ; la chaîne du flux `deploiement.demande` est intacte, trois
// entrées signées.
#[tokio::test]
async fn demande_d_agent_autorisee_par_une_personne_puis_appliquee() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let executant = b.emetteur("executant", Service, &[RENDRE_COMPTE]).await;

    let a1 = b.executer(demander(d), &agent).await.unwrap();
    assert_eq!(a1.flux_type, contrat::FluxType::DeploiementDemande);
    assert_eq!(a1.flux_id.as_str(), d.to_string());
    assert_eq!(a1.version.get(), 1);
    assert!(!a1.doublon);
    // La demande d'un agent reste une proposition.
    let demande = b.service.demande(d).await.unwrap().unwrap();
    assert_eq!(demande.etat(), EtatDemande::Demandee);

    let a2 = b.executer(autoriser(d), &personne).await.unwrap();
    assert_eq!(a2.version.get(), 2);
    assert_eq!(
        b.service.demande(d).await.unwrap().unwrap().etat(),
        EtatDemande::Autorisee
    );

    let a3 = b
        .executer(constater_application(d), &executant)
        .await
        .unwrap();
    assert_eq!(a3.version.get(), 3);
    assert_eq!(
        b.service.demande(d).await.unwrap().unwrap().etat(),
        EtatDemande::Appliquee
    );

    let v = b.verdict(&flux(d)).await;
    assert!(matches!(v, Verdict::Intacte { entrees: 3, .. }), "{v:?}");
    if let Verdict::Intacte { dernier_hash, .. } = v {
        assert_eq!(
            dernier_hash.map(|h| h.to_string()),
            Some(a3.hash_entree.as_str().to_owned())
        );
    }
}

// @happy — l'exécutant constate un échec, pour un motif de la liste fermée.
#[tokio::test]
async fn echec_constate_par_l_executant() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let executant = b.emetteur("executant", Service, &[RENDRE_COMPTE]).await;
    b.executer(demander(d), &agent).await.unwrap();
    b.executer(autoriser(d), &personne).await.unwrap();
    b.executer(constater_echec(d, "reconciliation_echouee"), &executant)
        .await
        .unwrap();
    assert_eq!(
        b.service.demande(d).await.unwrap().unwrap().etat(),
        EtatDemande::Echouee
    );
}

// @security — un agent n'autorise jamais, même muni de la portée : refusé par le noyau
// (`personne_seulement`, tiré de la table des actes), rien n'est écrit (ADR-019 § 2, SEC-002).
#[tokio::test]
async fn agent_qui_autorise_refuse_par_le_noyau() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER, PRODUCTION]).await;
    b.executer(demander(d), &agent).await.unwrap();
    assert_eq!(
        b.executer(autoriser(d), &agent).await,
        Err(ErreurCommande::Habilitation(
            ErreurHabilitation::ActeurNonHumain
        ))
    );
    assert_eq!(b.entrees(d).await, 1);
}

// @security — un service ne demande jamais, même muni de la portée : refusé par le domaine.
#[tokio::test]
async fn service_qui_demande_refuse() {
    let b = Banc::new();
    let d = id();
    let executant = b.emetteur("executant", Service, &[DEMANDER]).await;
    assert_eq!(
        b.executer(demander(d), &executant).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::NatureNonAdmise))
    );
    assert_eq!(b.entrees(d).await, 0);
}

// @security — une personne ne constate pas : le constat est l'affaire du jeton machine de
// l'exécutant (ADR-019 § 3).
#[tokio::test]
async fn personne_ou_agent_qui_constate_refuse() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER, RENDRE_COMPTE]).await;
    let personne = b
        .emetteur("1", Personne, &[PRODUCTION, RENDRE_COMPTE])
        .await;
    b.executer(demander(d), &agent).await.unwrap();
    b.executer(autoriser(d), &personne).await.unwrap();
    for e in [&personne, &agent] {
        assert_eq!(
            b.executer(constater_application(d), e).await,
            Err(ErreurCommande::Domaine(ErreurDomaine::NatureNonAdmise))
        );
    }
    assert_eq!(b.entrees(d).await, 2);
}

// @security — la portée d'`Autoriser` est celle de l'environnement visé : la portée `dev` ne
// suffit pas pour une cible `production`.
#[tokio::test]
async fn portee_d_un_autre_environnement_refusee() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[DEV]).await;
    b.executer(demander(d), &agent).await.unwrap();
    assert_eq!(
        b.executer(autoriser(d), &personne).await,
        Err(ErreurCommande::Habilitation(ErreurHabilitation::HorsPortee))
    );
    assert_eq!(b.entrees(d).await, 1);
}

// @security — le porteur de la portée `dev` qui écrit `dev` sur une demande `production` passe
// la portée, mais pas le domaine : la cible consentie doit être celle de la demande (L1-3). Idem
// pour chacun des trois autres champs de la cible.
#[tokio::test]
async fn autorisation_d_une_cible_differente_refusee() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[DEV, PRODUCTION]).await;
    b.executer(demander(d), &agent).await.unwrap();
    for retouche in [
        ("environnement", "dev"),
        ("application", "carnet"),
        ("revision", "0000000000000000000000000000000000000000"),
        ("substrat", "vps-k3s"),
    ] {
        assert_eq!(
            b.executer(autoriser_avec(d, Some(retouche)), &personne)
                .await,
            Err(ErreurCommande::Domaine(ErreurDomaine::CibleDifferente)),
            "{retouche:?}"
        );
    }
    assert_eq!(b.entrees(d).await, 1);
}

// @security — maker-checker (ADR-010) : la personne qui a demandé n'autorise pas elle-même ; une
// autre personne habilitée, oui.
#[tokio::test]
async fn meme_personne_qui_demande_et_autorise_refusee() {
    let b = Banc::new();
    let d = id();
    let p1 = b.emetteur("1", Personne, &[DEMANDER, PRODUCTION]).await;
    let p2 = b.emetteur("2", Personne, &[PRODUCTION]).await;
    b.executer(demander(d), &p1).await.unwrap();
    assert_eq!(
        b.executer(autoriser(d), &p1).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::MemeDemandeur))
    );
    assert_eq!(b.entrees(d).await, 1);
    b.executer(autoriser(d), &p2).await.unwrap();
    assert_eq!(b.entrees(d).await, 2);
}

// @negative — un constat avant l'autorisation est refusé, rien n'est écrit.
#[tokio::test]
async fn constat_avant_autorisation_refuse() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let executant = b.emetteur("executant", Service, &[RENDRE_COMPTE]).await;
    b.executer(demander(d), &agent).await.unwrap();
    assert_eq!(
        b.executer(constater_application(d), &executant).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::NonAutorisee))
    );
    assert_eq!(
        b.executer(constater_echec(d, "chaine_rompue"), &executant)
            .await,
        Err(ErreurCommande::Domaine(ErreurDomaine::NonAutorisee))
    );
    assert_eq!(b.entrees(d).await, 1);
}

// @negative — un second constat est refusé : l'état est final (un nouveau message, pas un rejeu).
#[tokio::test]
async fn double_constat_refuse() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let executant = b.emetteur("executant", Service, &[RENDRE_COMPTE]).await;
    b.executer(demander(d), &agent).await.unwrap();
    b.executer(autoriser(d), &personne).await.unwrap();
    b.executer(constater_application(d), &executant)
        .await
        .unwrap();
    assert_eq!(
        b.executer(constater_application(d), &executant).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::ObjetClos))
    );
    assert_eq!(
        b.executer(constater_echec(d, "chaine_rompue"), &executant)
            .await,
        Err(ErreurCommande::Domaine(ErreurDomaine::ObjetClos))
    );
    assert_eq!(b.entrees(d).await, 3);
}

// @negative — un motif hors de la liste fermée ne passe pas le contrat : la commande ne se lit
// même pas, aucun texte libre n'atteint le domaine (L1-4).
#[test]
fn motif_hors_liste_refuse_au_contrat() {
    let d = id();
    for motif in ["autre", "Chaine_rompue", "la grappe est tombée", ""] {
        let c = constater_echec(d, motif);
        assert!(
            serde_json::from_value::<contrat::Commande>(c).is_err(),
            "motif « {motif} » accepté"
        );
    }
    for motif in [
        "revision_introuvable",
        "reconciliation_echouee",
        "point_irreversible",
        "substrat_different",
        "chaine_rompue",
        "depot_non_conforme",
    ] {
        assert!(serde_json::from_value::<contrat::Commande>(constater_echec(d, motif)).is_ok());
    }
}

// @edge — une seconde autorisation identique, d'une autre personne, est sans effet : elle rend
// l'accusé du premier fait, marqué doublon ; le rejeu du même message aussi.
#[tokio::test]
async fn seconde_autorisation_identique_sans_effet() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let p1 = b.emetteur("1", Personne, &[PRODUCTION]).await;
    let p2 = b.emetteur("2", Personne, &[PRODUCTION]).await;
    b.executer(demander(d), &agent).await.unwrap();
    let premiere = b.executer(autoriser(d), &p1).await.unwrap();
    let message = autoriser(d);
    let seconde = b.executer(message.clone(), &p2).await.unwrap();
    assert!(seconde.doublon);
    assert_eq!(seconde.fait_id, premiere.fait_id);
    assert_eq!(seconde.version, premiere.version);
    let rejeu = b.executer(message, &p2).await.unwrap();
    assert!(rejeu.doublon);
    assert_eq!(rejeu.fait_id, premiere.fait_id);
    assert_eq!(b.entrees(d).await, 2);
}

// @edge — le même message de demande rejoué rend le même accusé, sans second fait.
#[tokio::test]
async fn le_meme_message_rejoue_un_seul_effet() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let message = demander(d);
    let a = b.executer(message.clone(), &agent).await.unwrap();
    let r = b.executer(message, &agent).await.unwrap();
    assert!(r.doublon);
    assert_eq!(r.fait_id, a.fait_id);
    assert_eq!(b.entrees(d).await, 1);
}

// @negative — demande déjà ouverte ; autorisation d'une demande inconnue.
#[tokio::test]
async fn demande_existante_ou_inconnue() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[DEMANDER]).await;
    let personne = b.emetteur("1", Personne, &[PRODUCTION]).await;
    b.executer(demander(d), &agent).await.unwrap();
    assert_eq!(
        b.executer(demander(d), &agent).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::ObjetExistant))
    );
    assert_eq!(
        b.executer(autoriser(id()), &personne).await,
        Err(ErreurCommande::Domaine(ErreurDomaine::ObjetInconnu))
    );
}

// @security — sans la portée de demande, un agent ne dépose rien.
#[tokio::test]
async fn agent_sans_portee_refuse() {
    let b = Banc::new();
    let d = id();
    let agent = b.emetteur("agent", Agent, &[RENDRE_COMPTE]).await;
    assert_eq!(
        b.executer(demander(d), &agent).await,
        Err(ErreurCommande::Habilitation(ErreurHabilitation::HorsPortee))
    );
    assert_eq!(b.entrees(d).await, 0);
}

// @negative — une commande de l'OS d'associé n'est pas un acte du déploiement : elle ne se
// construit pas comme commande de déploiement.
#[test]
fn commande_d_un_autre_module_refusee() {
    let b = Banc::new();
    let c: contrat::Commande = serde_json::from_value(commande(
        "associe.conflit.Signaler",
        json!({
            "conflit_id": id().to_string(),
            "objet": { "espace": "rfc", "identifiant": "rfc-0001" }
        }),
    ))
    .unwrap();
    let e = deploiement_application::Emetteur {
        acteur: kongruenz_kernel::enveloppe::ActeurId::try_from("sujet-fictif-1").unwrap(),
        nature: Personne,
        role: kongruenz_kernel::enveloppe::Role::try_from("associe").unwrap(),
        jeton_id: kongruenz_kernel::enveloppe::JetonId::try_from("jti-fictif-1").unwrap(),
    };
    assert_eq!(
        deploiement_application::CommandeRecue::depuis_contrat(
            c,
            e,
            b.maintenant,
            kongruenz_kernel::enveloppe::TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736")
                .unwrap(),
        ),
        Err(ErreurCommande::SchemaInvalide)
    );
}
