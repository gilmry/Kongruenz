//! Banc d'essai des cas d'usage du déploiement : adaptateurs en mémoire du noyau
//! (`kongruenz-memoire`), horloge fixe, données fictives. Chaque acteur fictif n'est désigné que
//! par un pseudonyme (`sujet-fictif-<n>`).
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie du banc"
)]

use std::sync::Arc;

use chrono::{TimeZone, Utc};
use deploiement_application::{
    CommandeRecue, Emetteur, ErreurCommande, Politique, ServiceDeploiement,
};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{Verdict, verifier_chaine};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::LectureAudit;
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{
    HabilitationsMemoire, MagasinAuditMemoire, RevocationsMemoire, SignataireLocal,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// Révision fictive : un commit complet.
pub const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";

pub struct Banc {
    pub magasin: Arc<MagasinAuditMemoire>,
    pub habilitations: Arc<HabilitationsMemoire>,
    pub signataire: Arc<SignataireLocal>,
    pub service: ServiceDeploiement,
    pub maintenant: OccurredAt,
}

pub fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 14, 10, 0, 0).unwrap())
}

pub fn id() -> Uuid {
    Uuid::now_v7()
}

impl Banc {
    pub fn new() -> Self {
        let magasin = Arc::new(MagasinAuditMemoire::new());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let revocations = Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330)));
        let signataire = Arc::new(SignataireLocal::new("local-essai").unwrap());
        let service = ServiceDeploiement::new(
            magasin.clone(),
            habilitations.clone(),
            revocations,
            signataire.clone(),
            Arc::new(FixedClock::new(maintenant())),
            Politique::default(),
        )
        .unwrap();
        Self {
            magasin,
            habilitations,
            signataire,
            service,
            maintenant: maintenant(),
        }
    }

    /// Un émetteur fictif `n`, de nature `nature`, dont l'habilitation (portées `portees`, niveau
    /// 2) est déposée sous son `jti`, comme le fait l'adaptateur d'entrée.
    pub async fn emetteur(&self, n: &str, nature: NatureActeur, portees: &[&str]) -> Emetteur {
        let role = match nature {
            NatureActeur::Personne => "associe",
            NatureActeur::Agent => "agent",
            NatureActeur::Service => "executant",
        };
        let e = Emetteur {
            acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
            nature,
            role: Role::try_from(role).unwrap(),
            jeton_id: JetonId::try_from(format!("jti-fictif-{n}-{role}-{}", portees.len()))
                .unwrap(),
        };
        self.habilitations
            .deposer(
                e.jeton_id.clone(),
                Habilitation {
                    sujet: e.acteur.clone(),
                    nature_acteur: nature,
                    role: e.role.clone(),
                    portees: portees
                        .iter()
                        .map(|p| Portee::try_from(*p).unwrap())
                        .collect(),
                    niveau: Niveau(2),
                    expire_le: OccurredAt(self.maintenant.0 + chrono::Duration::seconds(300)),
                    emis_le: self.maintenant,
                    session: None,
                },
            )
            .await
            .unwrap();
        e
    }

    pub fn commande(&self, json: Value, e: &Emetteur) -> CommandeRecue {
        let c: contrat::Commande = serde_json::from_value(json).unwrap();
        CommandeRecue::depuis_contrat(
            c,
            e.clone(),
            self.maintenant,
            TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap(),
        )
        .unwrap()
    }

    pub async fn executer(
        &self,
        json: Value,
        e: &Emetteur,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        self.service.executer(self.commande(json, e)).await
    }

    /// Nombre d'entrées du flux de la demande.
    pub async fn entrees(&self, demande: Uuid) -> usize {
        self.magasin
            .charger(&deploiement_application::flux(demande))
            .await
            .unwrap()
            .len()
    }

    /// Le rejeu de la chaîne d'un flux, avec le trousseau du signataire.
    pub async fn verdict(&self, flux: &StreamId) -> Verdict {
        let entrees = self.magasin.charger(flux).await.unwrap();
        verifier_chaine(flux, &entrees, &self.signataire.trousseau())
    }
}

/// `Demander` pour la cible fictive (Taginy, production, poste-k3d).
pub fn demander(demande: Uuid) -> Value {
    commande(
        "deploiement.demande.Demander",
        json!({
            "demande_id": demande.to_string(),
            "application": "taginy",
            "revision": REVISION,
            "environnement": "production",
            "substrat": "poste-k3d"
        }),
    )
}

/// `Autoriser` de la même cible, retouchée par `retouche` (champ, valeur).
pub fn autoriser_avec(demande: Uuid, retouche: Option<(&str, &str)>) -> Value {
    let mut charge = json!({
        "demande_id": demande.to_string(),
        "application": "taginy",
        "revision": REVISION,
        "environnement": "production",
        "substrat": "poste-k3d",
        "autorisation": "autoriser"
    });
    if let Some((champ, valeur)) = retouche {
        charge[champ] = json!(valeur);
    }
    commande("deploiement.demande.Autoriser", charge)
}

pub fn autoriser(demande: Uuid) -> Value {
    autoriser_avec(demande, None)
}

pub fn constater_application(demande: Uuid) -> Value {
    commande(
        "deploiement.demande.ConstaterApplication",
        json!({ "demande_id": demande.to_string(), "revision": REVISION, "substrat": "poste-k3d" }),
    )
}

pub fn constater_echec(demande: Uuid, motif: &str) -> Value {
    commande(
        "deploiement.demande.ConstaterEchec",
        json!({ "demande_id": demande.to_string(), "substrat": "poste-k3d", "motif": motif }),
    )
}

pub fn commande(type_: &str, charge: Value) -> Value {
    let mut c = json!({ "message_id": id().to_string(), "type": type_, "version": 1 });
    c["charge"] = charge;
    c
}
