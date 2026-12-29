//! TE-E09 (SEC-011, NFR-E04) contre un vrai PostgreSQL : deux demandes au même instant sous un même
//! `message_id`, dans les trois OS, sous le rôle applicatif. Un seul fait est écrit, personne ne reçoit
//! l'accusé d'autrui ni celui d'une autre demande ; la seconde de deux demandes identiques reçoit
//! l'accusé d'origine ou `conflit_de_version`, puis « doublon » au renvoi (PO, 2026-12-29).
//!
//! Le rendez-vous est posé juste avant l'écriture : les deux demandes ont tout lu avant que l'une n'écrive.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use associe_application::{ErreurJournal, JournalAudit};
use associe_postgres::JournalPostgres;
use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use kongruenz_contrat::{CodeRefus, Commande};
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, MessageId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::{
    ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
};
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{HabilitationsMemoire, RevocationsMemoire, SignataireLocal};
use kongruenz_postgres::MagasinAuditPostgres;
use serde_json::{Value, json};
use tokio::sync::Barrier;
use uuid::Uuid;

const TOURS: usize = 10;
const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const PORTEES: [&str; 5] = [
    "entite:constituer",
    "associe.rfc.proposer",
    "associe.rfc.consentir",
    "deploiement:demander",
    "deploiement:autoriser:production",
];

/// Le vrai magasin ; les deux premières écritures qui suivent [`RendezVous::armer`] s'attendent.
struct RendezVous {
    magasin: MagasinAuditPostgres,
    journal: JournalPostgres,
    attendues: AtomicUsize,
    barriere: Barrier,
}

impl RendezVous {
    fn armer(&self) {
        self.attendues.store(2, Ordering::SeqCst);
    }

    async fn avant_ecriture(&self) {
        let pris = self
            .attendues
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1));
        if pris.is_ok() {
            self.barriere.wait().await;
        }
    }
}

#[async_trait]
impl LectureAudit for RendezVous {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        self.magasin.charger(flux).await
    }
}

#[async_trait]
impl MessagesTraites for RendezVous {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        self.magasin.deja_traite(id).await
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        self.avant_ecriture().await;
        self.magasin.marquer(traite).await
    }
}

#[async_trait]
impl MagasinAudit for RendezVous {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        self.avant_ecriture().await;
        self.magasin.ajouter(entree, traite).await
    }
}

#[async_trait]
impl JournalAudit for RendezVous {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        self.journal.charger(flux).await
    }

    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal> {
        self.journal.deja_traite(id).await
    }

    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurJournal> {
        self.avant_ecriture().await;
        self.journal.ajouter(entree, traite).await
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurJournal> {
        self.avant_ecriture().await;
        self.journal.marquer(traite).await
    }

    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        self.journal.lire(apres, limite).await
    }
}

fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 29, 10, 0, 0).unwrap())
}

fn id() -> Uuid {
    Uuid::now_v7()
}

/// Ce que reçoit le client : l'identifiant du fait et la marque « doublon », ou le code du refus.
type Issue = Result<(String, bool), Option<CodeRefus>>;

/// Une demande : son émetteur (1 à 3) et la commande.
type Envoi = (u8, Value);

struct Banc {
    magasin: Arc<RendezVous>,
    habilitations: Arc<HabilitationsMemoire>,
    entite: entite_application::ServiceEntite,
    deploiement: deploiement_application::ServiceDeploiement,
    associe: associe_application::ServiceAssocie,
}

/// Reçoit `$v` de l'acteur `$n` dans l'OS `$os`, comme le fait son adaptateur d'entrée.
macro_rules! recevoir {
    ($os:ident, $service:expr, $jeton:expr, $n:expr, $v:expr) => {{
        let commande: Commande = serde_json::from_value($v.clone()).unwrap();
        let emetteur = $os::Emetteur {
            acteur: acteur($n),
            nature: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            jeton_id: $jeton,
        };
        let trace = TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap();
        let recue = $os::CommandeRecue::depuis_contrat(commande, emetteur, maintenant(), trace);
        $service
            .executer(recue.unwrap())
            .await
            .map_err(|e| e.code())
    }};
}

fn acteur(n: u8) -> ActeurId {
    ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap()
}

impl Banc {
    fn new() -> Self {
        let magasin = MagasinAuditPostgres::paresseux(&super::var("KZ_PG_APP")).unwrap();
        let magasin = Arc::new(RendezVous {
            journal: JournalPostgres::new(magasin.clone()),
            magasin,
            attendues: AtomicUsize::new(0),
            barriere: Barrier::new(2),
        });
        let h = Arc::new(HabilitationsMemoire::new());
        let r = Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330)));
        let s = Arc::new(SignataireLocal::new("local-essai").unwrap());
        let horloge = Arc::new(FixedClock::new(maintenant()));
        Self {
            entite: entite_application::ServiceEntite::new(
                magasin.clone(),
                h.clone(),
                r.clone(),
                s.clone(),
                horloge.clone(),
                entite_application::Politique::default(),
            )
            .unwrap(),
            deploiement: deploiement_application::ServiceDeploiement::new(
                magasin.clone(),
                h.clone(),
                r.clone(),
                s.clone(),
                horloge.clone(),
                deploiement_application::Politique::default(),
            )
            .unwrap(),
            associe: associe_application::ServiceAssocie::new(
                magasin.clone(),
                h.clone(),
                r,
                s,
                horloge,
                associe_application::Politique::default(),
            )
            .unwrap(),
            magasin,
            habilitations: h,
        }
    }

    /// Un jeton neuf de la personne `n` : un renvoi arrive souvent sous un autre jeton.
    async fn jeton(&self, n: u8) -> JetonId {
        let jeton = JetonId::try_from(format!("jti-course-{}", id().simple())).unwrap();
        let habilitation = Habilitation {
            sujet: acteur(n),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: PORTEES
                .iter()
                .map(|p| Portee::try_from(*p).unwrap())
                .collect(),
            niveau: Niveau(2),
            expire_le: OccurredAt(maintenant().0 + chrono::Duration::seconds(300)),
            emis_le: maintenant(),
            session: None,
        };
        self.habilitations
            .deposer(jeton.clone(), habilitation)
            .await
            .unwrap();
        jeton
    }

    async fn envoyer(&self, (n, v): &Envoi) -> Issue {
        let jeton = self.jeton(*n).await;
        let type_ = v["type"].as_str().unwrap();
        if type_.starts_with("entite.") {
            recevoir!(entite_application, self.entite, jeton, *n, v)
                .map(|a| (a.fait_id.as_str().to_owned(), a.doublon))
        } else if type_.starts_with("deploiement.") {
            recevoir!(deploiement_application, self.deploiement, jeton, *n, v)
                .map(|a| (a.fait_id.as_str().to_owned(), a.doublon))
        } else {
            recevoir!(associe_application, self.associe, jeton, *n, v)
                .map(|a| (a.fait_id.0.to_string(), a.doublon))
        }
    }

    /// Les faits du flux de `v` : leur identifiant et leur auteur.
    async fn faits(&self, v: &Value) -> Vec<(String, ActeurId)> {
        let (flux, champ) = match v["type"].as_str().unwrap().split_once('.').unwrap().0 {
            "entite" => ("entite.entite", "entite_id"),
            "deploiement" => ("deploiement.demande", "demande_id"),
            _ => ("associe.rfc", "proposition_id"),
        };
        let objet = Uuid::parse_str(v["charge"][champ].as_str().unwrap()).unwrap();
        let flux = StreamId::new(flux, objet);
        let entrees = self.magasin.magasin.charger(&flux).await.unwrap();
        entrees
            .iter()
            .map(|e| {
                let env = &e.enveloppe;
                (env.message_id().0.to_string(), env.acteur().clone())
            })
            .collect()
    }

    /// Les deux envois au même instant, chacun prêt à écrire avant que l'autre n'écrive.
    async fn ensemble(&self, a: &Envoi, b: &Envoi) -> [Issue; 2] {
        self.magasin.armer();
        let course = async { tokio::join!(self.envoyer(a), self.envoyer(b)) };
        let issues = tokio::time::timeout(Duration::from_secs(20), course).await;
        issues
            .expect("les deux demandes arrivent à l'écriture")
            .into()
    }

    /// Deux envois identiques d'une personne : `neufs` fait écrit, l'accusé d'origine ou un conflit pour
    /// la seconde, puis « doublon » au renvoi. Rend le nombre de conflits.
    async fn identiques(&self, envoi: &Envoi, neufs: usize, cas: &str) -> usize {
        let avant = self.faits(&envoi.1).await.len();
        let issues = self.ensemble(envoi, envoi).await;
        let faits = self.faits(&envoi.1).await;
        assert_eq!(faits.len(), avant + neufs, "{cas} : {issues:?}");
        let premieres = issues.iter().filter(|i| matches!(i, Ok((_, false))));
        assert_eq!(premieres.count(), neufs, "{cas} : {issues:?}");
        let conflits = issues.iter().filter(|i| i.is_err()).count();
        assert!(conflits < 2, "{cas} : {issues:?}");
        let renvoi = self.envoyer(envoi).await.expect(cas);
        assert!(renvoi.1, "{cas} : {renvoi:?}");
        for issue in issues {
            match issue {
                Ok((fait, _)) => assert_eq!(fait, renvoi.0, "{cas}"),
                Err(code) => assert_eq!(code, Some(CodeRefus::ConflitDeVersion), "{cas}"),
            }
        }
        assert!(faits.iter().any(|(f, _)| *f == renvoi.0), "{cas}");
        assert_eq!(self.faits(&envoi.1).await, faits, "{cas} : renvoi");
        conflits
    }

    /// Deux envois d'origine différente sous un même message : un seul est acquitté, l'autre est en
    /// conflit, tout de suite et au renvoi ; `neufs` fait écrit, par l'auteur acquitté.
    async fn differents(&self, a: &Envoi, b: &Envoi, neufs: usize, cas: &str) {
        assert_eq!(a.1["message_id"], b.1["message_id"], "{cas}");
        let mut flux = vec![&a.1];
        if a.1["charge"] != b.1["charge"] {
            flux.push(&b.1);
        }
        let mut avant = 0;
        for v in &flux {
            avant += self.faits(v).await.len();
        }
        let issues = self.ensemble(a, b).await;
        let mut faits = Vec::new();
        for v in &flux {
            faits.extend(self.faits(v).await);
        }
        assert_eq!(faits.len(), avant + neufs, "{cas} : {issues:?}");
        let acquittes = issues.iter().filter(|i| i.is_ok()).count();
        assert_eq!(acquittes, 1, "{cas} : {issues:?}");
        for (envoi, issue) in [a, b].into_iter().zip(issues) {
            let renvoi = self.envoyer(envoi).await;
            if let Ok((fait, doublon)) = issue {
                assert_eq!(doublon, neufs == 0, "{cas}");
                let par_lui = |(f, auteur): &(String, ActeurId)| {
                    *f == fait && (neufs == 0 || *auteur == acteur(envoi.0))
                };
                assert!(faits.iter().any(par_lui), "{cas}");
                assert_eq!(renvoi, Ok((fait, true)), "{cas}");
            } else {
                assert_eq!(issue, Err(Some(CodeRefus::ConflitDeVersion)), "{cas}");
                assert_eq!(renvoi, Err(Some(CodeRefus::ConflitDeVersion)), "{cas}");
            }
        }
    }

    /// Les quatre courses d'un OS. `ouvrir` crée un objet neuf ; `acte` est un acte que les personnes 2
    /// et 3 peuvent chacune poser une fois sur cet objet, sans effet la seconde fois.
    async fn courir(&self, ouvrir: fn(Uuid) -> Value, acte: fn(Uuid) -> Value) {
        let mut conflits = 0;
        for _ in 0..TOURS {
            conflits += self.identiques(&(1, ouvrir(id())), 1, "ouvrir").await;
            let (a, b) = (ouvrir(id()), ouvrir(id()));
            let b = sous_le_message_de(&a, b);
            self.differents(&(1, a), &(1, b), 1, "deux objets").await;

            let objet = id();
            self.envoyer(&(1, ouvrir(objet))).await.unwrap();
            let v = acte(objet);
            self.differents(&(2, v.clone()), &(3, v), 1, "deux personnes")
                .await;
            for n in [2, 3] {
                self.envoyer(&(n, acte(objet))).await.unwrap();
            }
            let v = acte(objet);
            let cas = "sans effet, deux personnes";
            self.differents(&(2, v.clone()), &(3, v), 0, cas).await;
            let cas = "sans effet, une personne";
            assert_eq!(self.identiques(&(2, acte(objet)), 0, cas).await, 0);
        }
        println!("ouvrir : {conflits} conflit(s) sur {TOURS} courses, puis doublon au renvoi");
    }
}

fn commande(type_: &str, charge: &Value) -> Value {
    json!({ "message_id": id().to_string(), "type": type_, "version": 1, "charge": charge })
}

fn sous_le_message_de(autre: &Value, mut v: Value) -> Value {
    v["message_id"] = autre["message_id"].clone();
    v
}

fn constitution(entite: Uuid) -> Value {
    let personne = |n: u8| acteur(n).to_string();
    let charge = json!({
        "entite_id": entite.to_string(),
        "forme": { "pays": "be", "type": "asbl" },
        "plafond": 3,
        "fondateurs": [personne(1), personne(2), personne(3), personne(4)],
        "organes": { "assemblee_generale": id().to_string(),
                     "organe_administration": id().to_string() },
        "organe_designe": "organe_administration",
        "qualites": [id().to_string(), id().to_string(), id().to_string(), id().to_string()],
        "administrateurs_initiaux": [{ "personne": personne(1), "mandat_id": id().to_string() }]
    });
    commande("entite.entite.ProposerConstitution", &charge)
}

fn consentir_constitution(entite: Uuid) -> Value {
    let charge =
        json!({ "entite_id": entite.to_string(), "consentement": "consentir_constitution" });
    commande("entite.entite.ConsentirConstitution", &charge)
}

fn demande(objet: Uuid) -> Value {
    let charge = json!({
        "demande_id": objet.to_string(), "application": "taginy", "revision": REVISION,
        "environnement": "production", "substrat": "poste-k3d" });
    commande("deploiement.demande.Demander", &charge)
}

fn autorisation(objet: Uuid) -> Value {
    let mut v = demande(objet);
    v["type"] = json!("deploiement.demande.Autoriser");
    v["charge"]["autorisation"] = json!("autoriser");
    v
}

fn proposition(objet: Uuid) -> Value {
    let charge = json!({
        "proposition_id": objet.to_string(),
        "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } });
    commande("associe.rfc.Proposer", &charge)
}

fn consentement(objet: Uuid) -> Value {
    let charge = json!({ "proposition_id": objet.to_string(), "consentement": "consentir" });
    commande("associe.rfc.Consentir", &charge)
}

// @security @edge — SEC-011, NFR-E04 : l'OS d'entité.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn sec_011_course_reelle_dans_l_entite() {
    Banc::new()
        .courir(constitution, consentir_constitution)
        .await;
}

// @security @edge — SEC-011, NFR-E04 : l'OS d'associé.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn sec_011_course_reelle_dans_l_associe() {
    Banc::new().courir(proposition, consentement).await;
}

// @security @edge — SEC-011, NFR-E04 : le déploiement. Une autorisation acquittée existe toujours.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn sec_011_course_reelle_dans_le_deploiement() {
    Banc::new().courir(demande, autorisation).await;
}
