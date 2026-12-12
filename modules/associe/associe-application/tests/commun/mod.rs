//! Banc d'essai des cas d'usage : adaptateurs en mémoire, horloge fixe, données fictives.
//! Chaque associé fictif n'est désigné que par un pseudonyme (`sujet-fictif-<n>`).
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie du banc"
)]

use std::sync::Arc;

use associe_application::lecture::SourceTrousseau;
use associe_application::memoire::JournalAuditMemoire;
use associe_application::{
    Accuse, CommandeRecue, Emetteur, ErreurCommande, Lecture, Politique, Projection, ServiceAssocie,
};
use chrono::{TimeZone, Utc};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{Verdict, verifier_chaine};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{HabilitationsMemoire, SignataireLocal};
use serde_json::{Value, json};
use uuid::Uuid;

/// Les cinq portées du rôle d'associé.
pub const PORTEES: [&str; 5] = [
    "associe.rfc.proposer",
    "associe.rfc.consentir",
    "associe.rfc.objecter",
    "associe.conflit.signaler",
    "associe.conflit.decider_escalade",
];

pub struct Banc {
    pub journal: Arc<JournalAuditMemoire>,
    pub habilitations: Arc<HabilitationsMemoire>,
    pub signataire: Arc<SignataireLocal>,
    pub service: Arc<ServiceAssocie>,
    pub maintenant: OccurredAt,
    /// La vue : abonnée aux faits par [`Banc::avec_vue`], absente sinon (FR-020 : couper la vue
    /// ne change rien aux commandes).
    pub projection: Arc<Projection>,
    pub lecture: Arc<Lecture>,
}

pub fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap())
}

impl Banc {
    pub fn new() -> Self {
        let journal = Arc::new(JournalAuditMemoire::new());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let signataire = Arc::new(SignataireLocal::new("local-essai").unwrap());
        let service = ServiceAssocie::new(
            journal.clone(),
            habilitations.clone(),
            signataire.clone(),
            Arc::new(FixedClock::new(maintenant())),
            Politique::default(),
        )
        .unwrap();
        let source = signataire.clone();
        let trousseau: SourceTrousseau = Arc::new(move || source.trousseau());
        let projection = Arc::new(Projection::new(trousseau.clone()));
        let lecture = Lecture::new(
            journal.clone(),
            projection.clone(),
            trousseau,
            Arc::new(FixedClock::new(maintenant())),
        );
        Self {
            journal,
            habilitations,
            signataire,
            service: Arc::new(service),
            maintenant: maintenant(),
            projection,
            lecture: Arc::new(lecture),
        }
    }

    /// Un banc dont la vue est abonnée aux faits.
    pub fn avec_vue() -> Self {
        let mut b = Self::new();
        let projection = b.projection.clone();
        b.abonner(projection);
        b
    }

    /// Un émetteur fictif n° `n`, dont l'habilitation (toutes portées, niveau 2) est déposée
    /// sous son `jti`, comme le fait l'adaptateur d'entrée après vérification du jeton.
    pub async fn emetteur(&self, n: u8, nature: NatureActeur) -> Emetteur {
        self.emetteur_avec(n, nature, &PORTEES).await
    }

    pub async fn emetteur_avec(&self, n: u8, nature: NatureActeur, portees: &[&str]) -> Emetteur {
        let nature_txt = match nature {
            NatureActeur::Personne => "personne",
            NatureActeur::Agent => "agent",
            NatureActeur::Service => "service",
        };
        let e = Emetteur {
            acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
            nature,
            role: Role::try_from("associe").unwrap(),
            jeton_id: JetonId::try_from(format!("jti-fictif-{n}-{nature_txt}-{}", portees.len()))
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
                    emis_le: OccurredAt(self.maintenant.0),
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

    pub async fn executer(&self, json: Value, e: &Emetteur) -> Result<Accuse, ErreurCommande> {
        self.service.executer(self.commande(json, e)).await
    }

    /// Abonne `a` aux faits ; seulement avant tout partage du service.
    pub fn abonner(&mut self, a: Arc<dyn associe_application::AbonneFaits>) {
        Arc::get_mut(&mut self.service)
            .expect("service déjà partagé")
            .abonner(a);
    }

    /// Le rejeu de la chaîne d'un flux, avec le trousseau du signataire.
    pub async fn verdict(&self, flux: &StreamId) -> Verdict {
        use associe_application::JournalAudit;
        let entrees = self.journal.charger(flux).await.unwrap();
        verifier_chaine(flux, &entrees, &self.signataire.trousseau())
    }
}

pub fn id() -> Uuid {
    Uuid::now_v7()
}

pub fn proposer(message: Uuid, proposition: Uuid) -> Value {
    json!({
        "message_id": message.to_string(),
        "type": "associe.rfc.Proposer",
        "version": 1,
        "charge": {
            "proposition_id": proposition.to_string(),
            "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" }
        }
    })
}

pub fn proposer_citant(message: Uuid, proposition: Uuid, conflit: Uuid) -> Value {
    let mut v = proposer(message, proposition);
    v["charge"]["conflit_escalade"] = json!(conflit.to_string());
    v
}

pub fn consentir(message: Uuid, proposition: Uuid) -> Value {
    json!({
        "message_id": message.to_string(),
        "type": "associe.rfc.Consentir",
        "version": 1,
        "charge": { "proposition_id": proposition.to_string(), "consentement": "consentir" }
    })
}

pub fn objecter(message: Uuid, proposition: Uuid, motif: &str) -> Value {
    json!({
        "message_id": message.to_string(),
        "type": "associe.rfc.Objecter",
        "version": 1,
        "charge": {
            "proposition_id": proposition.to_string(),
            "motif": motif,
            "reference": { "espace": "doctrine", "identifiant": "doctrine-fictive-2" }
        }
    })
}

pub fn signaler(message: Uuid, conflit: Uuid) -> Value {
    json!({
        "message_id": message.to_string(),
        "type": "associe.conflit.Signaler",
        "version": 1,
        "charge": {
            "conflit_id": conflit.to_string(),
            "objet": { "espace": "rfc", "identifiant": "rfc-fictive-1" }
        }
    })
}

pub fn decider(message: Uuid, conflit: Uuid) -> Value {
    json!({
        "message_id": message.to_string(),
        "type": "associe.conflit.DeciderEscalade",
        "version": 1,
        "charge": { "conflit_id": conflit.to_string(), "decision": "escalader" }
    })
}

pub fn flux_rfc(id: Uuid) -> StreamId {
    StreamId::new("associe.rfc", id)
}

pub fn flux_conflit(id: Uuid) -> StreamId {
    StreamId::new("associe.conflit", id)
}

pub fn code(r: Result<Accuse, ErreurCommande>) -> Option<contrat::CodeRefus> {
    r.err().and_then(ErreurCommande::code)
}

/// Juge une page contre le schéma `PageFaits` du contrat (formats compris).
pub fn valider_page(page: &Value) {
    let racine = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/contrat/schemas");
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{racine}/PageFaits.1.json")).unwrap(),
    )
    .unwrap();
    let v = jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap();
    let erreurs: Vec<String> = v.iter_errors(page).map(|e| e.to_string()).collect();
    assert!(erreurs.is_empty(), "page hors schéma : {erreurs:?}");
}
