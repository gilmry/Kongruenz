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
use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{Verdict, verifier_chaine};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role, SessionId, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::revocation::{Deconnexion, ErreurRevocation, Revocations};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{HabilitationsMemoire, RevocationsMemoire, SignataireLocal};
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
    /// Déconnexions reçues (story 1.10, A-14) : relues à chaque commande.
    pub revocations: Arc<RevocationsMemoire>,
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

/// Rétention des déconnexions du banc : un jeton de 300 s et 30 s de tolérance.
pub const fn retention() -> chrono::Duration {
    chrono::Duration::seconds(330)
}

/// Un registre des révocations qui ne répond pas.
pub struct RevocationsEnPanne;

#[async_trait]
impl Revocations for RevocationsEnPanne {
    async fn revoquer(&self, _: Deconnexion) -> Result<(), ErreurRevocation> {
        Err(ErreurRevocation::Indisponible)
    }
    async fn est_revoque(&self, _: &Habilitation) -> Result<bool, ErreurRevocation> {
        Err(ErreurRevocation::Indisponible)
    }
}

impl Banc {
    pub fn new() -> Self {
        Self::avec_port_revocations(None)
    }

    /// Un banc dont le registre des révocations est en panne.
    pub fn avec_revocations_en_panne() -> Self {
        Self::avec_port_revocations(Some(Arc::new(RevocationsEnPanne)))
    }

    fn avec_port_revocations(port: Option<Arc<dyn Revocations>>) -> Self {
        let journal = Arc::new(JournalAuditMemoire::new());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let revocations = Arc::new(RevocationsMemoire::new(retention()));
        let signataire = Arc::new(SignataireLocal::new("local-essai").unwrap());
        let service = ServiceAssocie::new(
            journal.clone(),
            habilitations.clone(),
            port.unwrap_or_else(|| revocations.clone()),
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
            revocations,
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

    /// Un associé fictif n° `n` (personne, toutes portées) dont le jeton porte la session
    /// `sid-fictif-<sid>` et fut émis `decalage` secondes après l'instant du banc.
    pub async fn emetteur_de_session(&self, n: u8, sid: u8, decalage: i64) -> Emetteur {
        let e = Emetteur {
            acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
            nature: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            jeton_id: JetonId::try_from(format!("jti-fictif-{n}-session-{sid}")).unwrap(),
        };
        let emis = OccurredAt(self.maintenant.0 + chrono::Duration::seconds(decalage));
        self.habilitations
            .deposer(
                e.jeton_id.clone(),
                Habilitation {
                    sujet: e.acteur.clone(),
                    nature_acteur: NatureActeur::Personne,
                    role: e.role.clone(),
                    portees: PORTEES
                        .iter()
                        .map(|p| Portee::try_from(*p).unwrap())
                        .collect(),
                    niveau: Niveau(2),
                    expire_le: OccurredAt(emis.0 + chrono::Duration::seconds(300)),
                    emis_le: emis,
                    session: Some(SessionId::try_from(format!("sid-fictif-{sid}")).unwrap()),
                },
            )
            .await
            .unwrap();
        e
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
