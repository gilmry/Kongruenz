//! Projection de vue et lecture (story 3.1 ; FR-020, FR-004).
//!
//! La [`Projection`] est un abonné aux faits audités. Avant d'appliquer un fait, elle recalcule son
//! hachage de charge et son hachage d'entrée, vérifie le chaînage sur le fait précédent du même
//! flux et la signature par le trousseau. Un fait qui échoue est refusé, non appliqué, et compté
//! (DoD-2, SEC-012). Elle ne garde que des valeurs de forme fermée : type, date, flux, version,
//! rôle et état, jamais l'acteur, le `jti` ni la charge (FR-020). Elle se reconstruit depuis le
//! journal : la vue n'est jamais une source. Les faits du déploiement consenti, qui partagent le
//! magasin d'audit depuis la story L.3, ne sont pas les siens : elle les ignore sans les compter,
//! et ils ont leur vue (`deploiement-application`, story L.3b ; attente-l3b, L3b-2).
//!
//! [`Lecture`] sert les deux lectures du contrat : une page de faits (`PageFaits`, jointe à l'état
//! des chaînes) et la vérification d'un flux (`Verification`). Elle n'a aucun accès aux commandes :
//! couper la vue ne change rien aux échanges.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use associe_domain::{Conflit, EtatConflit, EtatProposition, FaitConflit, Proposition};
use async_trait::async_trait;
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{EntreeAudit, Trousseau, Verdict, verifier_chaine};
use kongruenz_kernel::event_store::{Hash32, StreamId, Version, date_canonique, sha256};
use kongruenz_kernel::time::{Clock, OccurredAt};
use thiserror::Error;
use uuid::Uuid;

use crate::ports::{AbonneFaits, ErreurJournal, JournalAudit};
use crate::repli;

/// Source du trousseau : les clés publiques qui vérifient les signatures (la rotation ajoute des
/// clés, d'où une fonction plutôt qu'une valeur).
pub type SourceTrousseau = Arc<dyn Fn() -> Trousseau + Send + Sync>;

/// Raison d'un fait refusé par la projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum RefusProjection {
    #[error("la charge ne redonne pas son hachage")]
    Charge,
    #[error("un champ couvert ne redonne pas le hachage d'entrée")]
    Entree,
    #[error("signature invalide ou clé inconnue")]
    Signature,
    #[error("fait hors d'ordre ou mal chaîné dans son flux")]
    HorsOrdre,
    #[error("fait illisible ou d'un type hors de la vue")]
    Illisible,
}

#[derive(Debug, Default)]
struct Etat {
    /// Faits de la vue, par séquence.
    faits: BTreeMap<u64, contrat::Fait>,
    propositions: HashMap<Uuid, Proposition>,
    /// Faits de chaque conflit (deux au plus), repliés à chaque application.
    conflits: HashMap<Uuid, Vec<FaitConflit>>,
    /// Dernière version et dernier hachage appliqués, par flux.
    tetes: HashMap<StreamId, (Version, Hash32)>,
}

/// Projection de vue, en mémoire du processus (le port `Projection` du noyau et sa table
/// PostgreSQL attendent la story 1.7 ; attente-associe B-2).
pub struct Projection {
    trousseau: SourceTrousseau,
    etat: Mutex<Etat>,
    refus: AtomicU64,
}

impl std::fmt::Debug for Projection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Projection")
            .field("refus", &self.refus())
            .finish_non_exhaustive()
    }
}

const fn etat_proposition(e: EtatProposition) -> contrat::Etat {
    match e {
        EtatProposition::Ouverte => contrat::Etat::Ouverte,
        EtatProposition::Consentie => contrat::Etat::Consentie,
        EtatProposition::Objectee => contrat::Etat::Objectee,
    }
}

const fn etat_conflit(e: EtatConflit) -> contrat::Etat {
    match e {
        EtatConflit::EnAttenteDeDecision => contrat::Etat::ConflitEnAttenteDeDecision,
        EtatConflit::Escalade => contrat::Etat::ConflitEscalade,
    }
}

/// Le type de flux de la vue d'un type de message.
const fn flux_type(t: contrat::TypeMessage) -> contrat::FluxType {
    use contrat::TypeMessage as T;
    match t {
        T::RfcProposer
        | T::RfcConsentir
        | T::RfcObjecter
        | T::RfcProposee
        | T::RfcConsentementDonne
        | T::RfcObjectionLevee => contrat::FluxType::Rfc,
        T::ConflitSignaler
        | T::ConflitDeciderEscalade
        | T::ConflitSignale
        | T::ConflitEscaladeDecidee => contrat::FluxType::Conflit,
        T::DeploiementDemander
        | T::DeploiementAutoriser
        | T::DeploiementConstaterApplication
        | T::DeploiementConstaterEchec
        | T::DeploiementDemandee
        | T::DeploiementAutorisee
        | T::DeploiementAppliquee
        | T::DeploiementEchouee => contrat::FluxType::DeploiementDemande,
        T::EntiteProposerConstitution
        | T::EntiteConsentirConstitution
        | T::EntiteAdmettreMembre
        | T::EntiteRetirerMembre
        | T::EntiteOuvrirMandat
        | T::EntiteCloreMandat
        | T::EntiteReecrireForme
        | T::EntiteDurcirPlafond
        | T::EntiteProposerDecision
        | T::EntiteVoter
        | T::EntiteConstaterResultat
        | T::EntiteConstitutionProposee
        | T::EntiteConstitutionConsentie
        | T::EntiteMembreAdmis
        | T::EntiteMembreRetire
        | T::EntiteMandatOuvert
        | T::EntiteMandatClos
        | T::EntiteFormeReecrite
        | T::EntitePlafondDurci
        | T::EntiteDecisionProposee
        | T::EntiteVoixExprimee
        | T::EntiteResultatConstate => contrat::FluxType::Entite,
    }
}

/// Le nom du flux du contrat (`associe.rfc`, `associe.conflit`, `deploiement.demande`,
/// `entite.entite`).
#[must_use]
pub const fn nom_flux(t: contrat::FluxType) -> &'static str {
    match t {
        contrat::FluxType::Rfc => "associe.rfc",
        contrat::FluxType::Conflit => "associe.conflit",
        contrat::FluxType::DeploiementDemande => "deploiement.demande",
        contrat::FluxType::Entite => "entite.entite",
    }
}

/// Le type de flux du contrat d'un nom de flux (`associe.rfc`, `associe.conflit`,
/// `deploiement.demande`, `entite.entite`).
#[must_use]
pub fn flux_type_de(nom: &str) -> Option<contrat::FluxType> {
    [
        contrat::FluxType::Rfc,
        contrat::FluxType::Conflit,
        contrat::FluxType::DeploiementDemande,
        contrat::FluxType::Entite,
    ]
    .into_iter()
    .find(|t| nom_flux(*t) == nom)
}

/// Vrai si l'entrée n'est pas d'un flux du déploiement consenti : la vue et l'état des chaînes de
/// l'associé les laissent à la vue du déploiement (story L.3b). Un flux inconnu reste à l'associé,
/// qui le refuse et le compte comme avant.
fn de_l_associe(e: &EntreeAudit) -> bool {
    flux_type_de(&e.flux().aggregate_type) != Some(contrat::FluxType::DeploiementDemande)
}

/// La date d'une enveloppe, au format du contrat.
fn horodatage(d: OccurredAt) -> Result<contrat::Horodatage, RefusProjection> {
    contrat::Horodatage::try_from(date_canonique(d)).map_err(|_| RefusProjection::Illisible)
}

fn id_contrat(u: Uuid) -> Result<contrat::IdUuid, RefusProjection> {
    contrat::IdUuid::try_from(u.to_string()).map_err(|_| RefusProjection::Illisible)
}

impl Projection {
    /// Une projection vide, qui vérifie les signatures par `trousseau`.
    #[must_use]
    pub fn new(trousseau: SourceTrousseau) -> Self {
        Self {
            trousseau,
            etat: Mutex::new(Etat::default()),
            refus: AtomicU64::new(0),
        }
    }

    /// Nombre de faits refusés depuis la naissance (compteur `faits_refuses_total`).
    #[must_use]
    pub fn refus(&self) -> u64 {
        self.refus.load(Ordering::Relaxed)
    }

    /// Vérifie puis applique un fait audité.
    ///
    /// # Errors
    /// [`RefusProjection`] : le fait n'est pas appliqué et le refus est compté.
    pub fn appliquer(&self, sequence: u64, e: &EntreeAudit) -> Result<(), RefusProjection> {
        if !de_l_associe(e) {
            // Un fait d'un autre module (le déploiement) : ni appliqué, ni compté (L3b-2).
            return Ok(());
        }
        let r = self.verifier_et_appliquer(sequence, e);
        if r.is_err() {
            self.refus.fetch_add(1, Ordering::Relaxed);
        }
        r
    }

    fn verifier_et_appliquer(&self, sequence: u64, e: &EntreeAudit) -> Result<(), RefusProjection> {
        if sha256(&e.charge) != e.hash_charge {
            return Err(RefusProjection::Charge);
        }
        if e.recalculer_hash_entree() != e.hash_entree {
            return Err(RefusProjection::Entree);
        }
        (self.trousseau)()
            .verifier(&e.hash_entree, &e.signature)
            .map_err(|_| RefusProjection::Signature)?;
        let t = repli::type_de(e).map_err(|_| RefusProjection::Illisible)?;
        if e.enveloppe.role().as_str() != "associe" {
            return Err(RefusProjection::Illisible);
        }
        let sequence_vue = i64::try_from(sequence).map_err(|_| RefusProjection::Illisible)?;
        let version = NonZeroU64::new(e.version().0).ok_or(RefusProjection::HorsOrdre)?;
        let flux = e.flux();
        let id = e.enveloppe.agregat_id();

        let mut etat = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        let (derniere, precedent) = etat
            .tetes
            .get(&flux)
            .copied()
            .unwrap_or((Version::INITIAL, Hash32::GENESIS));
        if e.version() != derniere.next() || e.hash_precedent != precedent {
            return Err(RefusProjection::HorsOrdre);
        }
        let nouvel_etat = match flux_type(t) {
            contrat::FluxType::Rfc => {
                let fait = repli::fait_proposition(e).map_err(|_| RefusProjection::Illisible)?;
                let p = etat
                    .propositions
                    .get(&id)
                    .map_or_else(
                        || Proposition::replier([&fait]),
                        |p| {
                            let mut p = p.clone();
                            p.appliquer(&fait).map(|()| Some(p))
                        },
                    )
                    .map_err(|_| RefusProjection::Illisible)?
                    .ok_or(RefusProjection::Illisible)?;
                let et = etat_proposition(p.etat());
                etat.propositions.insert(id, p);
                et
            }
            contrat::FluxType::Conflit => {
                let fait = repli::fait_conflit(e).map_err(|_| RefusProjection::Illisible)?;
                let mut faits = etat.conflits.get(&id).cloned().unwrap_or_default();
                faits.push(fait);
                let c = Conflit::replier(&faits)
                    .map_err(|_| RefusProjection::Illisible)?
                    .ok_or(RefusProjection::Illisible)?;
                etat.conflits.insert(id, faits);
                etat_conflit(c.etat())
            }
            // Écarté par `appliquer` avant toute vérification (L3b-2) ; s'il passait, refusé.
            // L'entité : aucun fait n'existe encore ; la story E5.1 l'écarte de la même façon.
            contrat::FluxType::DeploiementDemande | contrat::FluxType::Entite => {
                return Err(RefusProjection::Illisible);
            }
        };
        let ligne = contrat::Fait {
            sequence: sequence_vue,
            type_message: t,
            vocabulaire: e.enveloppe.vocabulaire().into(),
            survenu_le: horodatage(e.enveloppe.survenu_le())?,
            flux_type: flux_type(t),
            flux_id: id_contrat(id)?,
            version,
            role: contrat::Role::Associe,
            etat: nouvel_etat,
        };
        etat.faits.insert(sequence, ligne);
        etat.tetes.insert(flux, (e.version(), e.hash_entree));
        drop(etat);
        Ok(())
    }

    /// Les faits de séquence strictement supérieure à `apres`, au plus `limite` ; `suivant` est
    /// la séquence du dernier fait rendu s'il en reste d'autres.
    #[must_use]
    pub fn faits(&self, apres: u64, limite: usize) -> (Vec<contrat::Fait>, Option<i64>) {
        let etat = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        let mut reste = etat
            .faits
            .range(apres.saturating_add(1)..)
            .map(|(_, f)| f.clone());
        let page: Vec<contrat::Fait> = reste.by_ref().take(limite).collect();
        let suivant = if reste.next().is_some() {
            page.last().map(|f| f.sequence)
        } else {
            None
        };
        drop(etat);
        (page, suivant)
    }

    /// Oublie tout et rejoue le journal depuis le début (la vue se reconstruit depuis l'audit).
    ///
    /// # Errors
    /// Journal indisponible.
    pub async fn reconstruire(&self, journal: &dyn JournalAudit) -> Result<(), ErreurJournal> {
        *self.etat.lock().unwrap_or_else(PoisonError::into_inner) = Etat::default();
        let mut apres = 0;
        loop {
            let lot = journal.lire(apres, 500).await?;
            let Some((derniere, _)) = lot.last() else {
                return Ok(());
            };
            apres = *derniere;
            for (sequence, e) in &lot {
                // Un fait refusé est compté et laissé de côté, comme à la réception.
                let _ = self.appliquer(*sequence, e);
            }
        }
    }
}

#[async_trait]
impl AbonneFaits for Projection {
    async fn recevoir(&self, sequence: u64, entree: &EntreeAudit) {
        // Refus compté dans `refus()` ; un fait refusé n'est jamais appliqué.
        let _ = self.appliquer(sequence, entree);
    }
}

/// Refus d'une lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurLecture {
    /// Paramètre hors du contrat (`limite` hors de 1..=200).
    #[error("paramètre hors contrat")]
    HorsContrat,
    /// Le journal ne répond pas.
    #[error(transparent)]
    Journal(#[from] ErreurJournal),
}

impl ErreurLecture {
    /// Le code de refus du contrat ; `None` pour une panne technique.
    #[must_use]
    pub const fn code(self) -> Option<contrat::CodeRefus> {
        match self {
            Self::HorsContrat => Some(contrat::CodeRefus::SchemaInvalide),
            Self::Journal(_) => None,
        }
    }
}

/// Limite par défaut d'une page (contrat : `limite`, défaut 50).
pub const LIMITE_PAR_DEFAUT: usize = 50;

/// Les lectures du contrat de vue.
pub struct Lecture {
    journal: Arc<dyn JournalAudit>,
    projection: Arc<Projection>,
    trousseau: SourceTrousseau,
    horloge: Arc<dyn Clock>,
}

impl std::fmt::Debug for Lecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lecture").finish_non_exhaustive()
    }
}

/// Le contrat d'un verdict du noyau, pour un flux de `entrees` entrées lues.
fn verification(
    t: contrat::FluxType,
    id: Uuid,
    lues: usize,
    verdict: Verdict,
) -> Result<contrat::Verification, ErreurLecture> {
    let flux_id =
        contrat::IdUuid::try_from(id.to_string()).map_err(|_| ErreurLecture::HorsContrat)?;
    Ok(match verdict {
        Verdict::Intacte {
            entrees,
            dernier_hash,
        } => contrat::Verification {
            flux_type: t,
            flux_id,
            resultat: contrat::ResultatChaine::Intacte,
            entrees,
            dernier_hash: dernier_hash
                .map(|h| contrat::Empreinte::try_from(h.to_string()))
                .transpose()
                .map_err(|_| ErreurLecture::HorsContrat)?,
            rupture: None,
        },
        // Pour une chaîne rompue, `entrees` compte les entrées lues `[à confirmer, A-5]`.
        Verdict::Rompue { version, raison } => contrat::Verification {
            flux_type: t,
            flux_id,
            resultat: contrat::ResultatChaine::Rompue,
            entrees: lues as u64,
            dernier_hash: None,
            rupture: Some(contrat::Rupture {
                version: NonZeroU64::new(version.0).ok_or(ErreurLecture::HorsContrat)?,
                raison: raison.into(),
            }),
        },
    })
}

impl Lecture {
    /// Les lectures sur le journal, la projection et le trousseau.
    #[must_use]
    pub fn new(
        journal: Arc<dyn JournalAudit>,
        projection: Arc<Projection>,
        trousseau: SourceTrousseau,
        horloge: Arc<dyn Clock>,
    ) -> Self {
        Self {
            journal,
            projection,
            trousseau,
            horloge,
        }
    }

    /// Une page de faits (`GET /v1/faits`), jointe à l'état des chaînes : `rompue` dès qu'un flux
    /// l'est `[à confirmer, attente-associe B-6]`.
    ///
    /// # Errors
    /// [`ErreurLecture::HorsContrat`] si `limite` sort de 1..=200 ; journal indisponible.
    pub async fn page_faits(
        &self,
        apres: Option<u64>,
        limite: Option<usize>,
    ) -> Result<contrat::PageFaits, ErreurLecture> {
        let limite = limite.unwrap_or(LIMITE_PAR_DEFAUT);
        if !(1..=contrat::FAITS_PAR_PAGE).contains(&limite) {
            return Err(ErreurLecture::HorsContrat);
        }
        let chaine = self.etat_chaine().await?;
        let (faits, suivant) = self.projection.faits(apres.unwrap_or(0), limite);
        Ok(contrat::PageFaits {
            faits: contrat::Faits::try_from(faits).map_err(|_| ErreurLecture::HorsContrat)?,
            suivant,
            chaine,
        })
    }

    /// L'état des chaînes : chaque flux de l'associé du journal rejoué et vérifié, à l'instant de
    /// la lecture. Les flux du déploiement n'y entrent pas : leur chaîne se lit sur la vue d'une
    /// demande et par la vérification de son flux `[à confirmer, attente-l3b L3b-2]`.
    ///
    /// # Errors
    /// Journal indisponible.
    pub async fn etat_chaine(&self) -> Result<contrat::EtatChaine, ErreurLecture> {
        let mut par_flux: HashMap<StreamId, Vec<EntreeAudit>> = HashMap::new();
        let mut apres = 0;
        loop {
            let lot = self.journal.lire(apres, 500).await?;
            let Some((derniere, _)) = lot.last() else {
                break;
            };
            apres = *derniere;
            for (_, e) in lot.into_iter().filter(|(_, e)| de_l_associe(e)) {
                par_flux.entry(e.flux()).or_default().push(e);
            }
        }
        let trousseau = (self.trousseau)();
        let rompue = par_flux.iter().any(|(flux, entrees)| {
            matches!(
                verifier_chaine(flux, entrees, &trousseau),
                Verdict::Rompue { .. }
            )
        });
        Ok(contrat::EtatChaine {
            derniere_verification: contrat::Horodatage::try_from(date_canonique(
                self.horloge.now(),
            ))
            .map_err(|_| ErreurLecture::HorsContrat)?,
            resultat: if rompue {
                contrat::ResultatChaine::Rompue
            } else {
                contrat::ResultatChaine::Intacte
            },
        })
    }

    /// La vérification d'un flux (`GET /v1/audit/{flux_type}/{flux_id}/verification`). Un flux
    /// sans entrée est une chaîne vide, intacte `[à confirmer, attente-associe B-7]`.
    ///
    /// # Errors
    /// Journal indisponible.
    pub async fn verifier_flux(
        &self,
        t: contrat::FluxType,
        id: Uuid,
    ) -> Result<contrat::Verification, ErreurLecture> {
        let flux = StreamId::new(nom_flux(t), id);
        let entrees = self.journal.charger(&flux).await?;
        let verdict = verifier_chaine(&flux, &entrees, &(self.trousseau)());
        verification(t, id, entrees.len(), verdict)
    }
}
