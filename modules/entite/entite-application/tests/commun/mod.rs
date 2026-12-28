//! Banc des cas d'usage de l'entité : adaptateurs en mémoire du noyau, horloge fixe, données
//! fictives. Chaque personne n'est désignée que par un pseudonyme (`sujet-fictif-<n>`).
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie du banc"
)]

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{Duration, TimeZone, Utc};
use entite_application::{CommandeRecue, Emetteur, ErreurCommande, Politique, ServiceEntite, flux};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{
    CleId, EntreeAudit, ErreurSignataire, Signataire, SignatureEntree, Verdict, sceller,
    verifier_chaine,
};
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, SessionId, TraceId,
};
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
pub const TRACE: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

pub fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 22, 10, 0, 0).unwrap())
}

/// L'instant où l'entrée reçoit la commande : 60 s avant l'horloge du service. Une date prise de
/// l'enveloppe de la commande se distingue ainsi de celle du serveur (SEC-019).
pub fn recue_le() -> OccurredAt {
    OccurredAt(maintenant().0 - Duration::seconds(60))
}

pub fn id() -> Uuid {
    Uuid::now_v7()
}

pub fn personne(n: u32) -> String {
    format!("sujet-fictif-{n}")
}

/// Un travail joué au milieu d'une commande.
pub type Intercale = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Le magasin du noyau en mémoire, qui compte toutes ses écritures (tous flux confondus : « rien
/// d'écrit » se juge sur le magasin entier) et rend la main avant chaque opération. Des commandes
/// envoyées ensemble avancent donc du même pas : toutes lisent avant que l'une n'écrive.
#[derive(Default)]
pub struct Magasin {
    /// Ce qui s'intercale juste après la énième lecture (entrées ou messages traités), et ce rang.
    intercale: Mutex<Option<(usize, Intercale)>>,
    interne: MagasinAuditMemoire,
    entrees: Mutex<Vec<EntreeAudit>>,
    marques: Mutex<Vec<MessageId>>,
    /// Toute lecture d'un flux échoue : une ligne hors forme en base.
    pub illisible: AtomicBool,
}

impl Magasin {
    pub fn entrees(&self) -> Vec<EntreeAudit> {
        self.entrees.lock().unwrap().clone()
    }

    /// Joue `travail` juste après la `rang`-ième lecture à venir, avant de rendre ce qu'elle a lu :
    /// une course, au point voulu, sans hasard.
    pub fn intercaler(&self, rang: usize, travail: Intercale) {
        *self.intercale.lock().unwrap() = Some((rang, travail));
    }

    /// Vrai si le travail intercalé attend encore.
    pub fn intercale_en_attente(&self) -> bool {
        self.intercale.lock().unwrap().is_some()
    }

    async fn apres_lecture(&self) {
        let travail = {
            let mut attente = self.intercale.lock().unwrap();
            match attente.take() {
                Some((1, travail)) => Some(travail),
                Some((rang, travail)) => {
                    *attente = Some((rang - 1, travail));
                    None
                }
                None => None,
            }
        };
        if let Some(travail) = travail {
            travail.await;
        }
    }

    /// Entrées ajoutées et messages marqués, tous flux confondus.
    pub fn ecritures(&self) -> (usize, usize) {
        (
            self.entrees.lock().unwrap().len(),
            self.marques.lock().unwrap().len(),
        )
    }
}

#[async_trait]
impl LectureAudit for Magasin {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        tokio::task::yield_now().await;
        if self.illisible.load(Ordering::SeqCst) {
            return Err(ErreurMagasin::Illisible);
        }
        let lu = self.interne.charger(flux).await;
        self.apres_lecture().await;
        lu
    }
}

#[async_trait]
impl MessagesTraites for Magasin {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        tokio::task::yield_now().await;
        let lu = self.interne.deja_traite(id).await;
        self.apres_lecture().await;
        lu
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        tokio::task::yield_now().await;
        let id = traite.message_id;
        self.interne.marquer(traite).await?;
        self.marques.lock().unwrap().push(id);
        Ok(())
    }
}

#[async_trait]
impl MagasinAudit for Magasin {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        tokio::task::yield_now().await;
        let (copie, id) = (entree.clone(), traite.message_id);
        self.interne.ajouter(entree, traite).await?;
        self.entrees.lock().unwrap().push(copie);
        self.marques.lock().unwrap().push(id);
        Ok(())
    }
}

/// Le signataire local, que l'on coupe et rétablit (NFR-E03).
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

pub struct Banc {
    pub magasin: Arc<Magasin>,
    pub habilitations: Arc<HabilitationsMemoire>,
    pub revocations: Arc<RevocationsMemoire>,
    pub signataire: Arc<SignataireCoupable>,
    pub service: ServiceEntite,
}

impl Banc {
    pub fn new() -> Self {
        let magasin = Arc::new(Magasin::default());
        let habilitations = Arc::new(HabilitationsMemoire::new());
        let revocations = Arc::new(RevocationsMemoire::new(Duration::seconds(330)));
        let signataire = Arc::new(SignataireCoupable {
            interne: SignataireLocal::new("local-essai").unwrap(),
            coupe: AtomicBool::new(false),
        });
        let service = ServiceEntite::new(
            magasin.clone(),
            habilitations.clone(),
            revocations.clone(),
            signataire.clone(),
            Arc::new(FixedClock::new(maintenant())),
            Politique::default(),
        )
        .unwrap();
        Self {
            magasin,
            habilitations,
            revocations,
            signataire,
            service,
        }
    }

    /// Les mêmes ports, sous un autre niveau requis : ce que voit le binaire si la politique d'un
    /// acte est relevée.
    pub fn service_exigeant(&self, niveau_requis: u8) -> ServiceEntite {
        self.service_sous(Politique {
            niveau_requis: Niveau(niveau_requis),
            ..Politique::default()
        })
    }

    /// Les mêmes ports, sous une autre politique.
    pub fn service_sous(&self, politique: Politique) -> ServiceEntite {
        ServiceEntite::new(
            self.magasin.clone(),
            self.habilitations.clone(),
            self.revocations.clone(),
            self.signataire.clone(),
            Arc::new(FixedClock::new(maintenant())),
            politique,
        )
        .unwrap()
    }

    /// La personne `n`, portée `entite:constituer`, niveau 2.
    pub async fn fondateur(&self, n: u32) -> Emetteur {
        self.emetteur(n, NatureActeur::Personne, &[CONSTITUER])
            .await
    }

    pub async fn emetteur(&self, n: u32, nature: NatureActeur, portees: &[&str]) -> Emetteur {
        self.emetteur_retouche(n, nature, portees, |_| {}).await
    }

    /// L'acteur `n`, dont l'habilitation (retouchée par `f`) est déposée sous un `jti` neuf, comme
    /// le fait l'adaptateur d'entrée.
    pub async fn emetteur_retouche(
        &self,
        n: u32,
        nature: NatureActeur,
        portees: &[&str],
        f: impl FnOnce(&mut Habilitation),
    ) -> Emetteur {
        let role = match nature {
            NatureActeur::Personne => "associe",
            NatureActeur::Agent => "agent",
            NatureActeur::Service => "executant",
        };
        let e = Emetteur {
            acteur: ActeurId::try_from(personne(n)).unwrap(),
            nature,
            role: Role::try_from(role).unwrap(),
            jeton_id: JetonId::try_from(format!("jti-fictif-{}", id().simple())).unwrap(),
        };
        let mut h = Habilitation {
            sujet: e.acteur.clone(),
            nature_acteur: nature,
            role: e.role.clone(),
            portees: portees
                .iter()
                .map(|p| Portee::try_from(*p).unwrap())
                .collect(),
            niveau: Niveau(2),
            expire_le: OccurredAt(maintenant().0 + Duration::seconds(300)),
            emis_le: maintenant(),
            session: Some(SessionId::try_from(format!("sid-fictif-{n}")).unwrap()),
        };
        f(&mut h);
        self.habilitations
            .deposer(e.jeton_id.clone(), h)
            .await
            .unwrap();
        e
    }

    pub async fn executer_par(
        &self,
        service: &ServiceEntite,
        commande: &Value,
        e: &Emetteur,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        let c: contrat::Commande = serde_json::from_value(commande.clone()).unwrap();
        let recue = CommandeRecue::depuis_contrat(
            c,
            e.clone(),
            recue_le(),
            TraceId::try_from(TRACE).unwrap(),
        )?;
        service.executer(recue).await
    }

    pub async fn executer(
        &self,
        commande: &Value,
        e: &Emetteur,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        self.executer_par(&self.service, commande, e).await
    }

    /// `commande` est refusée sous `code`, et rien n'est écrit : ni entrée, dans aucun flux, ni
    /// message marqué. Le refus ne dit rien du jeton ni de la charge.
    pub async fn refusee_par(
        &self,
        service: &ServiceEntite,
        commande: &Value,
        e: &Emetteur,
        code: contrat::CodeRefus,
        cas: &str,
    ) {
        let avant = self.magasin.ecritures();
        let r = self.executer_par(service, commande, e).await;
        let refus = r.expect_err(cas);
        assert_eq!(refus.code(), Some(code), "{cas} : {refus:?}");
        assert_eq!(self.magasin.ecritures(), avant, "{cas} : une écriture");
        let dit = format!("{refus} {refus:?}");
        for seme in [e.jeton_id.to_string(), e.acteur.to_string()] {
            assert!(!dit.contains(&seme), "{cas} : le refus laisse voir {seme}");
        }
    }

    pub async fn refusee(
        &self,
        commande: &Value,
        e: &Emetteur,
        code: contrat::CodeRefus,
        cas: &str,
    ) {
        self.refusee_par(&self.service, commande, e, code, cas)
            .await;
    }

    /// Entrées du flux de l'entité.
    pub async fn flux_de(&self, entite: Uuid) -> Vec<EntreeAudit> {
        self.magasin.charger(&flux(entite)).await.unwrap()
    }

    /// Le rejeu de la chaîne d'une entité, avec le trousseau du signataire.
    pub async fn verdict(&self, entite: Uuid) -> Verdict {
        verifier_chaine(
            &flux(entite),
            &self.flux_de(entite).await,
            &self.signataire.interne.trousseau(),
        )
    }

    /// Scelle et pousse au flux de `entite`, hors de tout cas d'usage, un fait validement signé et
    /// chaîné dont la charge est `charge`.
    pub async fn pousser(&self, entite: Uuid, t: contrat::TypeMessage, charge: Value, acteur: u32) {
        let entrees = self.flux_de(entite).await;
        let version = entrees.last().map_or(
            kongruenz_kernel::event_store::Version::INITIAL,
            EntreeAudit::version,
        );
        let env = Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(
                t.vers_noyau(contrat::vocabulaires::VERSION_COURANTE)
                    .unwrap(),
            )
            .vocabulaire(t.vocabulaire().into())
            .survenu_le(maintenant())
            .agregat_id(entite)
            .agregat_version(version.next())
            .acteur(ActeurId::try_from(personne(acteur)).unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-pousse").unwrap())
            .trace_id(TraceId::try_from(TRACE).unwrap())
            .cause(MessageId::new())
            .construire()
            .unwrap();
        let charge: contrat::Charge = serde_json::from_value(charge).unwrap();
        let entree = sceller(entrees.last(), env, &charge, self.signataire.as_ref())
            .await
            .unwrap();
        self.magasin
            .ajouter(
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

pub fn commande(type_: &str, charge: &Value) -> Value {
    json!({ "message_id": id().to_string(), "type": type_, "version": 1, "charge": charge })
}

/// Charge d'une constitution fictive : fondateurs `fondateurs`, premier d'entre eux administrateur
/// initial, forme be/asbl, plafond 3, identifiants neufs.
pub fn charge_proposer(entite: Uuid, fondateurs: &[u32]) -> Value {
    json!({
        "entite_id": entite.to_string(),
        "forme": { "pays": "be", "type": "asbl" },
        "plafond": 3,
        "fondateurs": fondateurs.iter().map(|n| personne(*n)).collect::<Vec<_>>(),
        "organes": { "assemblee_generale": id().to_string(),
                     "organe_administration": id().to_string() },
        "organe_designe": "organe_administration",
        "qualites": fondateurs.iter().map(|_| id().to_string()).collect::<Vec<_>>(),
        "administrateurs_initiaux": [{ "personne": personne(fondateurs[0]),
                                       "mandat_id": id().to_string() }]
    })
}

pub fn charge_consentir(entite: Uuid) -> Value {
    json!({ "entite_id": entite.to_string(), "consentement": "consentir_constitution" })
}

pub const PROPOSER: &str = "entite.entite.ProposerConstitution";
pub const CONSENTIR: &str = "entite.entite.ConsentirConstitution";

pub fn proposer(entite: Uuid, fondateurs: &[u32]) -> Value {
    commande(PROPOSER, &charge_proposer(entite, fondateurs))
}

pub fn consentir(entite: Uuid) -> Value {
    commande(CONSENTIR, &charge_consentir(entite))
}

/// Portées des deux actes de la décision (story E3.1).
pub const PORTEE_PROPOSER: &str = "entite:proposer";
pub const PORTEE_VOTER: &str = "entite:voter";

pub const PROPOSER_DECISION: &str = "entite.entite.ProposerDecision";
pub const VOTER: &str = "entite.entite.Voter";

/// Une entité constituée : 1, 2 et 3 membres, 1 et 2 administrateurs. 3 n'a voix qu'à l'assemblée
/// générale, 9 n'est rien.
pub struct Constituee {
    pub entite: Uuid,
    /// Identifiants des deux organes.
    pub assemblee: Value,
    pub administration: Value,
    charge: Value,
}

impl Constituee {
    /// L'identifiant de la qualité de membre de `n`.
    pub fn qualite(&self, n: usize) -> Value {
        self.charge["qualites"][n - 1].clone()
    }

    /// L'identifiant du mandat de l'administrateur `n`.
    pub fn mandat(&self, n: usize) -> Value {
        self.charge["administrateurs_initiaux"][n - 1]["mandat_id"].clone()
    }

    /// Le titre de `n` à l'assemblée générale : sa qualité de membre.
    pub fn membre(&self, n: usize) -> Value {
        json!({ "type": "qualite_de_membre", "id": self.qualite(n) })
    }

    /// Le titre de `n` à l'administration : son mandat.
    pub fn administrateur(&self, n: usize) -> Value {
        json!({ "type": "mandat", "id": self.mandat(n) })
    }

    /// `ProposerDecision` de `objet`, sous un message et un `decision_id` neufs.
    pub fn proposer(&self, organe: &Value, titre: &Value, objet: &Value) -> Value {
        commande(
            PROPOSER_DECISION,
            &json!({ "entite_id": self.entite.to_string(), "decision_id": id().to_string(),
                     "organe_id": organe, "titre": titre, "objet": objet }),
        )
    }

    /// `Voter` sur `decision`, sous un message neuf.
    pub fn voter(&self, decision: &Value, titre: &Value, voix: &str) -> Value {
        commande(
            VOTER,
            &json!({ "entite_id": self.entite.to_string(), "decision_id": decision,
                     "titre": titre, "voix": voix }),
        )
    }
}

/// Un objet qui ne s'exécute pas : un document fictif, par son empreinte.
pub fn reference() -> Value {
    json!({ "type": "reference",
            "reference": { "espace": "document", "identifiant": "note-fictive-1",
                           "empreinte": "ab".repeat(32) } })
}

impl Banc {
    /// Constitue une entité au plafond `plafond` : quatre faits au flux.
    pub async fn constituee_au_plafond(&self, plafond: u8) -> Constituee {
        let entite = id();
        let mut charge = charge_proposer(entite, &[1, 2, 3]);
        charge["plafond"] = json!(plafond);
        charge["administrateurs_initiaux"] = json!([
            { "personne": personne(1), "mandat_id": id().to_string() },
            { "personne": personne(2), "mandat_id": id().to_string() },
        ]);
        let p1 = self.fondateur(1).await;
        self.executer(&commande(PROPOSER, &charge), &p1)
            .await
            .unwrap();
        for n in 1..=3 {
            let p = self.fondateur(n).await;
            self.executer(&consentir(entite), &p).await.unwrap();
        }
        Constituee {
            entite,
            assemblee: charge["organes"]["assemblee_generale"].clone(),
            administration: charge["organes"]["organe_administration"].clone(),
            charge,
        }
    }

    pub async fn constituee(&self) -> Constituee {
        self.constituee_au_plafond(3).await
    }

    /// La personne `n`, portées `entite:proposer` et `entite:voter`, niveau 2.
    pub async fn titulaire(&self, n: u32) -> Emetteur {
        self.emetteur(n, NatureActeur::Personne, &[PORTEE_PROPOSER, PORTEE_VOTER])
            .await
    }
}
