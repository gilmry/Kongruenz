//! Les cas d'usage de l'entité : proposer une constitution, y consentir (story E1.1).
//!
//! Rouge : [`ServiceEntite`] prend ses ports, ne lit et n'écrit rien. Aucune règle, aucun code de
//! refus n'est posé ici.

use std::sync::Arc;

use entite_domain::{Entite, ErreurDomaine};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::Signataire;
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::MagasinAudit;
use kongruenz_kernel::habilitation::{ErreurHabilitation, Habilitations, Niveau};
use kongruenz_kernel::revocation::Revocations;
use kongruenz_kernel::time::Clock;
use kongruenz_kernel::vocabulaire::ErreurVocabulaire;
use thiserror::Error;
use uuid::Uuid;

use crate::commande::CommandeRecue;

/// Refus d'une commande, ou échec technique. Ne porte jamais la charge ni le jeton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurCommande {
    #[error(transparent)]
    Habilitation(#[from] ErreurHabilitation),
    #[error(transparent)]
    Vocabulaire(#[from] ErreurVocabulaire),
    #[error("type d'événement soumis comme commande")]
    PasUneCommande,
    #[error("charge hors forme")]
    SchemaInvalide,
    #[error(transparent)]
    Domaine(#[from] ErreurDomaine),
    #[error("conflit de version")]
    ConflitDeVersion,
    #[error("signataire indisponible")]
    SignataireIndisponible,
    #[error("magasin d'audit indisponible")]
    Magasin,
    #[error("chaîne d'audit illisible")]
    ChaineIllisible,
    /// Rouge de E1.1 : le cas d'usage n'est pas écrit. À retirer au vert.
    #[error("cas d'usage pas encore écrit")]
    PasEncoreEcrit,
}

impl ErreurCommande {
    /// Le code de refus du contrat 0.5.0 (table des refus) ; `None` pour une panne technique.
    #[must_use]
    pub const fn code(self) -> Option<contrat::CodeRefus> {
        None
    }
}

/// Niveau exigé et plafond du rôle. Le plafond de l'entité n'est pas ici : il est relu de
/// l'agrégat replié (architecture § 2.6), jamais une constante ni un champ de l'enveloppe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Politique {
    pub niveau_requis: Niveau,
    pub plafond_role: Niveau,
}

impl Default for Politique {
    /// Les valeurs de la tranche (architecture § 3, table des portées).
    fn default() -> Self {
        Self {
            niveau_requis: Niveau(1),
            plafond_role: Niveau(3),
        }
    }
}

/// Nom du flux d'une entité (contrat 0.5.0, A-2).
pub const FLUX: &str = "entite.entite";

/// Le flux d'une entité : `entite.entite`, identifiant `entite_id`.
#[must_use]
pub fn flux(entite_id: Uuid) -> StreamId {
    StreamId::new(FLUX, entite_id)
}

/// Les cas d'usage de l'OS d'entité.
pub struct ServiceEntite {
    politique: Politique,
}

impl std::fmt::Debug for ServiceEntite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceEntite")
            .field("politique", &self.politique)
            .finish_non_exhaustive()
    }
}

impl ServiceEntite {
    /// Assemble les cas d'usage sur leurs ports.
    ///
    /// # Errors
    /// Si la table des vingt-deux types ne se construit pas (impossible par construction ; testé au
    /// contrat).
    pub fn new(
        _magasin: Arc<dyn MagasinAudit>,
        _habilitations: Arc<dyn Habilitations>,
        _revocations: Arc<dyn Revocations>,
        _signataire: Arc<dyn Signataire>,
        _horloge: Arc<dyn Clock>,
        politique: Politique,
    ) -> Result<Self, contrat::vocabulaires::ErreurTableTranche> {
        Ok(Self { politique })
    }

    /// Traite une commande et rend son accusé (contrat : `Accuse`).
    ///
    /// # Errors
    /// Un refus typé ([`ErreurCommande::code`]) ou une panne technique.
    #[allow(clippy::unused_async, reason = "rouge de E1.1 : signature seule")]
    pub async fn executer(&self, _c: CommandeRecue) -> Result<contrat::Accuse, ErreurCommande> {
        Err(ErreurCommande::PasEncoreEcrit)
    }

    /// L'état replié d'une entité.
    ///
    /// # Errors
    /// Magasin indisponible ; chaîne illisible.
    #[allow(clippy::unused_async, reason = "rouge de E1.1 : signature seule")]
    pub async fn entite(&self, _id: Uuid) -> Result<Option<Entite>, ErreurCommande> {
        Err(ErreurCommande::PasEncoreEcrit)
    }
}
