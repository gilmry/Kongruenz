//! Banc de la route des commandes (story L.3) : l'adaptateur HTTP de la tranche (`associe-http`)
//! monté avec l'OS d'associé et le déploiement consenti, sur les adaptateurs en mémoire du noyau,
//! comme le binaire les monte sur les adaptateurs réels : **mêmes** habilitations, révocations et
//! signataire pour les deux modules, un seul magasin d'audit (celui que la vérification relit).
//! Horloge fixe, jetons fictifs tirés au hasard, acteurs nommés par un pseudonyme.
//!
//! Story L.3b : la vue des demandes est montée comme le binaire la monte (abonnée au cas d'usage,
//! servie par `GET /v1/deploiements/{demande_id}`) ; le magasin garde l'ordre global de ses
//! entrées ([`MagasinSequence`]), pour que le journal de l'associé le relise comme PostgreSQL le
//! relit (reconstruction de sa vue et état de ses chaînes).
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie du banc"
)]
#![allow(
    clippy::future_not_send,
    reason = "le service de test d'actix-web tourne sur le fil du test : ses types ne sont pas Send"
)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use actix_web::http::StatusCode;
use actix_web::test::{self, TestRequest};
use actix_web::{App, web};
use associe_application::lecture::SourceTrousseau;
use associe_application::memoire::JournalAuditMemoire;
use associe_application::{
    Accuse, ErreurJournal, JournalAudit, Lecture, Politique, Projection, ServiceAssocie,
};
use associe_http::{
    Assemblage, LectureDeploiement, LectureIndisponible, ModuleCommandes, RefusJeton, Revocations,
    Sonde, VerificateurJeton, configurer,
};
use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use deploiement_application::{ErreurLectureDeploiement, LectureDeploiements, VueDeploiements};
use deploiement_http::EntreeDeploiement;
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::{EntreeAudit, sceller};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, MessageId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::{
    ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
};
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{
    HabilitationsMemoire, MagasinAuditMemoire, RevocationsMemoire, SignataireLocal,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// Révision fictive : un commit complet.
pub const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";

pub const DEMANDER: &str = "deploiement:demander";
pub const PRODUCTION: &str = "deploiement:autoriser:production";
pub const RENDRE_COMPTE: &str = "deploiement:rendre-compte";
pub const PROPOSER: &str = "associe.rfc.proposer";

pub fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 14, 10, 0, 0).unwrap())
}

/// Le magasin du noyau en mémoire, qui garde en plus l'ordre global de ses entrées (la séquence
/// de la table `audit_entrees` sur PostgreSQL).
#[derive(Debug, Default)]
pub struct MagasinSequence {
    interne: MagasinAuditMemoire,
    ordre: Mutex<Vec<EntreeAudit>>,
}

impl MagasinSequence {
    /// Toutes les entrées, dans l'ordre de leur ajout, numérotées depuis 1.
    pub fn toutes(&self) -> Vec<(u64, EntreeAudit)> {
        self.ordre
            .lock()
            .unwrap()
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, e)| (i as u64 + 1, e))
            .collect()
    }

    /// Ajoute une entrée déjà scellée, hors de tout cas d'usage (un fait écrit au magasin par un
    /// autre chemin que la route : rejeu, ou altération simulée).
    pub async fn pousser(&self, entree: EntreeAudit) {
        self.ajouter(
            entree,
            MessageTraite {
                message_id: MessageId::new(),
                resultat: Vec::new(),
            },
        )
        .await
        .unwrap();
    }
}

#[async_trait]
impl LectureAudit for MagasinSequence {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        self.interne.charger(flux).await
    }
}

#[async_trait]
impl MessagesTraites for MagasinSequence {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        self.interne.deja_traite(id).await
    }
    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        self.interne.marquer(traite).await
    }
}

#[async_trait]
impl MagasinAudit for MagasinSequence {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        let copie = entree.clone();
        self.interne.ajouter(entree, traite).await?;
        self.ordre.lock().unwrap().push(copie);
        Ok(())
    }
}

/// Le journal de l'associé vu sur le magasin du noyau, comme `associe-postgres` le voit sur
/// PostgreSQL : la vérification d'un flux et la relecture de la vue lisent le magasin où le
/// déploiement écrit. L'écriture par ce journal est indisponible (jamais un accord) : l'associé
/// écrit dans son propre journal en mémoire.
pub struct JournalSurMagasin(pub Arc<MagasinSequence>);

#[async_trait]
impl JournalAudit for JournalSurMagasin {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        self.0
            .charger(flux)
            .await
            .map_err(|_| ErreurJournal::Indisponible)
    }
    async fn deja_traite(&self, _: MessageId) -> Result<Option<Accuse>, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn ajouter(&self, _: EntreeAudit, _: MessageId, _: Accuse) -> Result<u64, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn marquer(&self, _: MessageId, _: Accuse) -> Result<(), ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        Ok(self
            .0
            .toutes()
            .into_iter()
            .filter(|(n, _)| *n > apres)
            .take(limite)
            .collect())
    }
}

/// Jetons fictifs : un texte aléatoire par émetteur. Aucun jeton littéral au dépôt.
#[derive(Debug, Default)]
pub struct Jetons(Mutex<HashMap<String, associe_application::Emetteur>>);

#[async_trait]
impl VerificateurJeton for Jetons {
    async fn verifier(&self, jeton: &str) -> Result<associe_application::Emetteur, RefusJeton> {
        self.0
            .lock()
            .unwrap()
            .get(jeton)
            .cloned()
            .ok_or(RefusJeton::Invalide)
    }
}

#[async_trait]
impl Revocations for Jetons {
    async fn inscrire(&self, _: &str) -> Result<(), RefusJeton> {
        Err(RefusJeton::Invalide)
    }
}

/// Sonde toujours prête.
pub struct Pret;

#[async_trait]
impl Sonde for Pret {
    async fn pret(&self) -> bool {
        true
    }
}

/// Le pont de l'adaptateur HTTP vers l'entrée du déploiement, tel que le binaire le monte
/// (`apps/kongruenz-monolith/src/aiguillage.rs`) : l'émetteur recopié champ à champ.
pub struct Pont(pub EntreeDeploiement);

#[async_trait]
impl ModuleCommandes for Pont {
    fn prend(&self, t: contrat::TypeMessage) -> bool {
        deploiement_http::prend(t)
    }

    async fn executer(
        &self,
        commande: contrat::Commande,
        e: associe_application::Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let emetteur = deploiement_application::Emetteur {
            acteur: e.acteur,
            nature: e.nature,
            role: e.role,
            jeton_id: e.jeton_id,
        };
        self.0.executer(commande, emetteur, maintenant, trace).await
    }
}

/// La vue des demandes, vue par l'adaptateur HTTP, comme le binaire la monte
/// (`apps/kongruenz-monolith/src/aiguillage.rs`).
pub struct PontLecture(pub Arc<LectureDeploiements>);

#[async_trait]
impl LectureDeploiement for PontLecture {
    async fn demande(
        &self,
        demande_id: Uuid,
    ) -> Result<Option<contrat::Deploiement>, LectureIndisponible> {
        match self.0.demande(demande_id).await {
            Ok(d) => Ok(Some(d)),
            Err(ErreurLectureDeploiement::Inconnue) => Ok(None),
            Err(ErreurLectureDeploiement::Magasin) => Err(LectureIndisponible),
        }
    }
}

pub struct Banc {
    /// Le magasin du noyau, où le déploiement écrit et que la vérification relit.
    pub magasin: Arc<MagasinSequence>,
    /// Le journal de l'associé.
    pub journal: Arc<JournalAuditMemoire>,
    pub habilitations: Arc<HabilitationsMemoire>,
    pub jetons: Arc<Jetons>,
    pub assemblage: Assemblage,
    /// Le signataire commun, et son trousseau.
    pub signataire: Arc<SignataireLocal>,
    pub trousseau: SourceTrousseau,
    /// La vue de l'associé (story 3.1) et celle des demandes (story L.3b).
    pub projection: Arc<Projection>,
    pub vue: Arc<VueDeploiements>,
}

impl Banc {
    /// L'associé et le déploiement, branchés sur la même route.
    pub fn new() -> Self {
        Self::monte(true)
    }

    /// L'associé seul : aucun module aiguillé.
    pub fn sans_deploiement() -> Self {
        Self::monte(false)
    }

    fn monte(avec_deploiement: bool) -> Self {
        let magasin = Arc::new(MagasinSequence::default());
        let journal = Arc::new(JournalAuditMemoire::new());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let revocations = Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330)));
        let signataire = Arc::new(SignataireLocal::new("local-essai").unwrap());
        let horloge = Arc::new(FixedClock::new(maintenant()));
        let associe = ServiceAssocie::new(
            journal.clone(),
            habilitations.clone(),
            revocations.clone(),
            signataire.clone(),
            horloge.clone(),
            Politique::default(),
        )
        .unwrap();
        let mut deploiement = deploiement_application::ServiceDeploiement::new(
            magasin.clone(),
            habilitations.clone(),
            revocations,
            signataire.clone(),
            horloge.clone(),
            deploiement_application::Politique::default(),
        )
        .unwrap();
        let source = signataire.clone();
        let trousseau: SourceTrousseau = Arc::new(move || source.trousseau());
        let projection = Arc::new(Projection::new(trousseau.clone()));
        let lecture = Lecture::new(
            Arc::new(JournalSurMagasin(magasin.clone())),
            projection.clone(),
            trousseau.clone(),
            horloge.clone(),
        );
        let vue = Arc::new(VueDeploiements::new(trousseau.clone()));
        deploiement.abonner(vue.clone());
        let deploiements: Option<Arc<dyn LectureDeploiement>> = avec_deploiement.then(|| {
            Arc::new(PontLecture(Arc::new(LectureDeploiements::new(
                vue.clone(),
                magasin.clone(),
                trousseau.clone(),
                horloge.clone(),
            )))) as Arc<dyn LectureDeploiement>
        });
        let jetons = Arc::new(Jetons::default());
        let mut modules: Vec<Arc<dyn ModuleCommandes>> = Vec::new();
        if avec_deploiement {
            modules.push(Arc::new(Pont(EntreeDeploiement::new(Arc::new(
                deploiement,
            )))));
        }
        let assemblage = Assemblage {
            service: Arc::new(associe),
            lecture: Arc::new(lecture),
            jetons: jetons.clone(),
            horloge,
            sonde: Arc::new(Pret),
            revocations: jetons.clone(),
            modules,
            deploiements,
        };
        Self {
            magasin,
            journal,
            habilitations,
            jetons,
            assemblage,
            signataire,
            trousseau,
            projection,
            vue,
        }
    }

    /// Le redémarrage du binaire, vu de la lecture : une vue des demandes neuve, reconstruite
    /// depuis tout le magasin dans l'ordre de ses entrées, puis servie à la place de l'ancienne.
    /// Rend aussi le nombre de faits refusés au rejeu.
    pub fn redemarrer(&mut self) -> u64 {
        let vue = Arc::new(VueDeploiements::new(self.trousseau.clone()));
        let toutes = self.magasin.toutes();
        let refuses = vue.rejouer(toutes.iter().map(|(_, e)| e));
        self.assemblage.deploiements =
            Some(Arc::new(PontLecture(Arc::new(LectureDeploiements::new(
                vue.clone(),
                self.magasin.clone(),
                self.trousseau.clone(),
                Arc::new(FixedClock::new(maintenant())),
            )))));
        self.vue = vue;
        refuses
    }

    /// `GET /v1/deploiements/<demande>`, portant `jeton`.
    pub async fn lire(&self, jeton: &str, demande: &str) -> (StatusCode, Value) {
        self.envoyer(
            TestRequest::get()
                .uri(&format!("/v1/deploiements/{demande}"))
                .insert_header(("Authorization", format!("Bearer {jeton}"))),
        )
        .await
    }

    /// `GET /v1/faits`, portant `jeton`.
    pub async fn faits(&self, jeton: &str) -> (StatusCode, Value) {
        self.envoyer(
            TestRequest::get()
                .uri("/v1/faits")
                .insert_header(("Authorization", format!("Bearer {jeton}"))),
        )
        .await
    }

    /// Les entrées du flux de la demande, au magasin du noyau.
    pub async fn flux_de(&self, demande: Uuid) -> Vec<EntreeAudit> {
        self.magasin
            .charger(&deploiement_application::flux(demande))
            .await
            .unwrap()
    }

    /// Scelle et pousse au magasin, hors de tout cas d'usage, un fait `Autorisee` de la demande
    /// pour la cible `cible` (sur la dernière entrée de son flux, signé par le signataire commun) :
    /// une autorisation que le cas d'usage n'écrirait jamais si `cible` diffère de la demande.
    pub async fn pousser_autorisation(&self, demande: Uuid, cible: &Value) {
        let entrees = self.flux_de(demande).await;
        let derniere = entrees.last().unwrap();
        let env = deploiement_application::service::enveloppe_du_fait(
            &derniere.enveloppe,
            contrat::TypeMessage::DeploiementAutorisee,
            derniere.version().next(),
            maintenant(),
        )
        .unwrap();
        let mut charge = cible.clone();
        charge["demande_id"] = json!(demande.to_string());
        charge["autorisation"] = json!("autoriser");
        let charge: contrat::Charge = serde_json::from_value(charge).unwrap();
        let entree = sceller(Some(derniere), env, &charge, self.signataire.as_ref())
            .await
            .unwrap();
        self.magasin.pousser(entree).await;
    }

    /// Un jeton fictif pour l'acteur `n`, de nature `nature` et de rôle `role`, dont
    /// l'habilitation (portées `portees`, niveau 2) est déposée sous son `jti`, comme le fait le
    /// pont des jetons du binaire (`JetonsNoyau`).
    pub async fn jeton(
        &self,
        n: &str,
        nature: NatureActeur,
        role: &str,
        portees: &[&str],
    ) -> String {
        let jti = format!("jti-fictif-{}", Uuid::now_v7().simple());
        let e = associe_application::Emetteur {
            acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
            nature,
            role: Role::try_from(role).unwrap(),
            jeton_id: JetonId::try_from(jti.as_str()).unwrap(),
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
                    expire_le: OccurredAt(maintenant().0 + chrono::Duration::seconds(300)),
                    emis_le: maintenant(),
                    session: None,
                },
            )
            .await
            .unwrap();
        let jeton = format!("fictif.{}", Uuid::now_v7().simple());
        self.jetons.0.lock().unwrap().insert(jeton.clone(), e);
        jeton
    }

    /// Envoie `req` à l'adaptateur ; rend le statut et le corps relu (JSON, ou `Null`).
    pub async fn envoyer(&self, req: TestRequest) -> (StatusCode, Value) {
        let donnees = web::Data::new(self.assemblage.clone());
        let app = test::init_service(App::new().configure(move |c| configurer(c, donnees))).await;
        let r = test::call_service(&app, req.to_request()).await;
        let statut = r.status();
        let corps = test::read_body(r).await;
        (
            statut,
            serde_json::from_slice(&corps).unwrap_or(Value::Null),
        )
    }

    /// `POST /v1/commandes` de `corps`, portant `jeton`.
    pub async fn commande(&self, jeton: &str, corps: &Value) -> (StatusCode, Value) {
        self.envoyer(
            TestRequest::post()
                .uri("/v1/commandes")
                .insert_header(("Authorization", format!("Bearer {jeton}")))
                .set_json(corps),
        )
        .await
    }

    /// `GET /v1/audit/deploiement.demande/<demande>/verification`, portant `jeton`.
    pub async fn verification(&self, jeton: &str, demande: Uuid) -> (StatusCode, Value) {
        self.envoyer(
            TestRequest::get()
                .uri(&format!(
                    "/v1/audit/deploiement.demande/{demande}/verification"
                ))
                .insert_header(("Authorization", format!("Bearer {jeton}"))),
        )
        .await
    }

    /// Nombre d'entrées du flux de la demande, au magasin du noyau.
    pub async fn entrees(&self, demande: Uuid) -> usize {
        self.flux_de(demande).await.len()
    }
}

pub fn commande(type_: &str, charge: Value) -> Value {
    let mut c = json!({ "message_id": Uuid::now_v7().to_string(), "type": type_, "version": 1 });
    c["charge"] = charge;
    c
}

/// `Demander` pour la cible fictive (Taginy, production, poste-k3d).
pub fn demander(demande: Uuid) -> Value {
    commande(
        "deploiement.demande.Demander",
        json!({ "demande_id": demande.to_string(), "application": "taginy", "revision": REVISION,
                "environnement": "production", "substrat": "poste-k3d" }),
    )
}

/// `Autoriser` de la même cible.
pub fn autoriser(demande: Uuid) -> Value {
    commande(
        "deploiement.demande.Autoriser",
        json!({ "demande_id": demande.to_string(), "application": "taginy", "revision": REVISION,
                "environnement": "production", "substrat": "poste-k3d",
                "autorisation": "autoriser" }),
    )
}

pub fn constater_application(demande: Uuid) -> Value {
    commande(
        "deploiement.demande.ConstaterApplication",
        json!({ "demande_id": demande.to_string(), "revision": REVISION, "substrat": "poste-k3d" }),
    )
}

/// `Proposer` de l'associé, sur un sujet fictif.
pub fn proposer(proposition: Uuid) -> Value {
    commande(
        "associe.rfc.Proposer",
        json!({ "proposition_id": proposition.to_string(),
                "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } }),
    )
}
