//! Banc de la route des commandes (story E1.1) : l'adaptateur HTTP de la tranche (`associe-http`)
//! monté avec l'OS d'associé et l'OS d'entité, sur les adaptateurs en mémoire du noyau : **mêmes**
//! habilitations, révocations et signataire pour les deux modules, un seul magasin d'audit pour
//! l'entité (celui que la vérification et la vue de l'associé relisent). Même montage que le banc
//! de `deploiement-http`, recopié : aucun OS ne dépend des tests d'un autre. Horloge fixe, jetons
//! fictifs tirés au hasard, acteurs nommés par un pseudonyme.
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie du banc"
)]
#![allow(
    clippy::future_not_send,
    reason = "le service de test d'actix-web tourne sur le fil du test : ses types ne sont pas Send"
)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use actix_web::http::StatusCode;
use actix_web::test::{self, TestRequest};
use actix_web::{App, web};
use associe_application::lecture::SourceTrousseau;
use associe_application::memoire::JournalAuditMemoire;
use associe_application::{
    ErreurJournal, JournalAudit, Lecture, Politique, Projection, ServiceAssocie,
};
use associe_http::{
    Assemblage, ModuleCommandes, RefusJeton, Revocations, Sonde, VerificateurJeton, configurer,
};
use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use entite_http::EntreeEntite;
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::{CleId, EntreeAudit, ErreurSignataire, Signataire, SignatureEntree};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, MessageId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::{Hash32, StreamId};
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

pub const CONSTITUER: &str = "entite:constituer";
pub const PROPOSER_RFC: &str = "associe.rfc.proposer";

pub fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 22, 10, 0, 0).unwrap())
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
/// PostgreSQL : la vérification d'un flux et la relecture de la vue lisent le magasin où
/// l'entité écrit. L'écriture par ce journal est indisponible (jamais un accord) : l'associé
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
    async fn deja_traite(&self, _: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn ajouter(&self, _: EntreeAudit, _: MessageTraite) -> Result<u64, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn marquer(&self, _: MessageTraite) -> Result<(), ErreurJournal> {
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

/// Le signataire local, que l'on coupe (NFR-E03).
pub struct SignataireCoupable {
    pub interne: SignataireLocal,
    pub coupe: AtomicBool,
}

#[async_trait]
impl Signataire for SignataireCoupable {
    async fn signer(&self, h: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        if self.coupe.load(Ordering::SeqCst) {
            return Err(ErreurSignataire::Indisponible);
        }
        self.interne.signer(h).await
    }

    fn cle_courante(&self) -> CleId {
        self.interne.cle_courante()
    }
}

/// Le pont de l'adaptateur HTTP vers l'entrée de l'entité, tel que le binaire le montera au vert
/// (`PontEntite`, `apps/kongruenz-monolith/src/aiguillage.rs`) : l'émetteur recopié champ à champ.
pub struct Pont(pub EntreeEntite);

#[async_trait]
impl ModuleCommandes for Pont {
    fn prend(&self, t: contrat::TypeMessage) -> bool {
        entite_http::prend(t)
    }

    async fn executer(
        &self,
        commande: contrat::Commande,
        e: associe_application::Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let emetteur = entite_application::Emetteur {
            acteur: e.acteur,
            nature: e.nature,
            role: e.role,
            jeton_id: e.jeton_id,
        };
        self.0.executer(commande, emetteur, maintenant, trace).await
    }
}

pub struct Banc {
    /// Le magasin du noyau, où l'entité écrit et que la vérification relit.
    pub magasin: Arc<MagasinSequence>,
    /// Le journal de l'associé.
    pub journal: Arc<JournalAuditMemoire>,
    pub habilitations: Arc<HabilitationsMemoire>,
    pub jetons: Arc<Jetons>,
    pub signataire: Arc<SignataireCoupable>,
    pub projection: Arc<Projection>,
    pub assemblage: Assemblage,
}

impl Banc {
    /// L'associé et l'entité, branchés sur la même route.
    pub fn new() -> Self {
        Self::monte(true)
    }

    /// L'associé seul : aucun module aiguillé, l'état d'avant E1.1.
    pub fn sans_entite() -> Self {
        Self::monte(false)
    }

    fn monte(avec_entite: bool) -> Self {
        let magasin = Arc::new(MagasinSequence::default());
        let journal = Arc::new(JournalAuditMemoire::new());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let revocations = Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330)));
        let signataire = Arc::new(SignataireCoupable {
            interne: SignataireLocal::new("local-essai").unwrap(),
            coupe: AtomicBool::new(false),
        });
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
        let entite = entite_application::ServiceEntite::new(
            magasin.clone(),
            habilitations.clone(),
            revocations,
            signataire.clone(),
            horloge.clone(),
            entite_application::Politique::default(),
        )
        .unwrap();
        let source = signataire.clone();
        let trousseau: SourceTrousseau = Arc::new(move || source.interne.trousseau());
        let projection = Arc::new(Projection::new(trousseau.clone()));
        let lecture = Lecture::new(
            Arc::new(JournalSurMagasin(magasin.clone())),
            projection.clone(),
            trousseau,
            horloge.clone(),
        );
        let jetons = Arc::new(Jetons::default());
        let mut modules: Vec<Arc<dyn ModuleCommandes>> = Vec::new();
        if avec_entite {
            modules.push(Arc::new(Pont(EntreeEntite::new(Arc::new(entite)))));
        }
        let assemblage = Assemblage {
            service: Arc::new(associe),
            lecture: Arc::new(lecture),
            jetons: jetons.clone(),
            horloge,
            sonde: Arc::new(Pret),
            revocations: jetons.clone(),
            modules,
            deploiements: None,
        };
        Self {
            magasin,
            journal,
            habilitations,
            jetons,
            signataire,
            projection,
            assemblage,
        }
    }

    /// Le jeton de la personne `n`, portée `entite:constituer`.
    pub async fn fondateur(&self, n: u32) -> String {
        self.jeton(n, NatureActeur::Personne, &[CONSTITUER], 300)
            .await
    }

    /// Un jeton fictif pour l'acteur `n`, dont l'habilitation (portées `portees`, niveau 2, échéance
    /// dans `duree` secondes) est déposée sous son `jti`, comme le fait le pont des jetons du
    /// binaire (`JetonsNoyau`).
    pub async fn jeton(
        &self,
        n: u32,
        nature: NatureActeur,
        portees: &[&str],
        duree: i64,
    ) -> String {
        let role = match nature {
            NatureActeur::Personne => "associe",
            NatureActeur::Agent => "agent",
            NatureActeur::Service => "executant",
        };
        let jti = format!("jti-fictif-{}", Uuid::now_v7().simple());
        let e = associe_application::Emetteur {
            acteur: ActeurId::try_from(personne(n)).unwrap(),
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
                    expire_le: OccurredAt(maintenant().0 + chrono::Duration::seconds(duree)),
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

    /// Envoie `req` à l'adaptateur, portant `jeton` ; rend le statut et le corps relu (JSON, ou
    /// `Null`).
    pub async fn envoyer(&self, req: TestRequest, jeton: &str) -> (StatusCode, Value) {
        let donnees = web::Data::new(self.assemblage.clone());
        let app = test::init_service(App::new().configure(move |c| configurer(c, donnees))).await;
        let req = req.insert_header(("Authorization", format!("Bearer {jeton}")));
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
            TestRequest::post().uri("/v1/commandes").set_json(corps),
            jeton,
        )
        .await
    }

    /// `GET` de `uri`, portant `jeton`.
    pub async fn lire(&self, jeton: &str, uri: &str) -> (StatusCode, Value) {
        self.envoyer(TestRequest::get().uri(uri), jeton).await
    }

    /// La commande est refusée sous ce statut et ce seul code, sans écho, et rien n'est écrit, ni au
    /// magasin de l'entité ni au journal de l'associé.
    pub async fn refusee(&self, jeton: &str, corps: &Value, statut: u16, code: &str, cas: &str) {
        let avant = self.ecrites();
        let (s, r) = self.commande(jeton, corps).await;
        assert_eq!((s.as_u16(), r), (statut, json!({ "code": code })), "{cas}");
        assert_eq!(self.ecrites(), avant, "{cas} : une écriture");
    }

    /// Entrées au magasin de l'entité, puis au journal de l'associé.
    pub fn ecrites(&self) -> (usize, usize) {
        (self.magasin.toutes().len(), self.journal.len())
    }
}

/// `ProposerDecision` d'une référence à un document fictif, sous un `decision_id` neuf.
pub fn proposer_decision(entite: Uuid, organe: &Value, titre: &Value) -> Value {
    commande(
        "entite.entite.ProposerDecision",
        &json!({
            "entite_id": entite.to_string(),
            "decision_id": Uuid::now_v7().to_string(),
            "organe_id": organe,
            "titre": titre,
            "objet": { "type": "reference",
                       "reference": { "espace": "document", "identifiant": "note-fictive-1" } }
        }),
    )
}

pub fn voter(entite: Uuid, decision: &Value, titre: &Value, voix: &str) -> Value {
    commande(
        "entite.entite.Voter",
        &json!({ "entite_id": entite.to_string(), "decision_id": decision, "titre": titre,
                 "voix": voix }),
    )
}

pub fn constater(entite: Uuid, decision: &Value, titre: &Value, resultat: &str) -> Value {
    commande(
        "entite.entite.ConstaterResultat",
        &json!({ "entite_id": entite.to_string(), "decision_id": decision, "titre": titre,
                 "resultat": resultat }),
    )
}

pub fn personne(n: u32) -> String {
    format!("sujet-fictif-{n}")
}

pub fn commande(type_: &str, charge: &Value) -> Value {
    json!({ "message_id": Uuid::now_v7().to_string(), "type": type_, "version": 1,
            "charge": charge })
}

/// `ProposerConstitution` : forme be/asbl, plafond 3, premier fondateur administrateur initial.
pub fn proposer(entite: Uuid, fondateurs: &[u32]) -> Value {
    let id = || Uuid::now_v7().to_string();
    commande(
        "entite.entite.ProposerConstitution",
        &json!({
            "entite_id": entite.to_string(),
            "forme": { "pays": "be", "type": "asbl" },
            "plafond": 3,
            "fondateurs": fondateurs.iter().map(|n| personne(*n)).collect::<Vec<_>>(),
            "organes": { "assemblee_generale": id(), "organe_administration": id() },
            "organe_designe": "organe_administration",
            "qualites": fondateurs.iter().map(|_| id()).collect::<Vec<_>>(),
            "administrateurs_initiaux": [{ "personne": personne(fondateurs[0]),
                                           "mandat_id": id() }]
        }),
    )
}

pub fn consentir(entite: Uuid) -> Value {
    commande(
        "entite.entite.ConsentirConstitution",
        &json!({ "entite_id": entite.to_string(), "consentement": "consentir_constitution" }),
    )
}

/// `Proposer` de l'associé, sur un sujet fictif.
pub fn proposer_rfc() -> Value {
    commande(
        "associe.rfc.Proposer",
        &json!({ "proposition_id": Uuid::now_v7().to_string(),
                 "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } }),
    )
}
