//! # entite-http
//!
//! Entrée de l'OS d'entité (ADR-022, architecture § 3 et § 4) par la route des commandes du contrat
//! (`POST /v1/commandes`, ADR-013). Pas de route propre : l'adaptateur HTTP de la tranche vérifie le
//! jeton et la forme, puis aiguille sur le type fermé de la commande ([`prend`]) ; le binaire le
//! branche par un pont qui recopie l'émetteur. Ce crate ne dépend d'aucun autre OS (gate `verify`,
//! V7) et ne décide rien. Seul crate de l'entité, avec le domaine et les cas d'usage, que le binaire
//! de la tranche peut lier (règle V5, A-3).

use std::sync::Arc;

use entite_application::{CommandeRecue, Emetteur, ErreurCommande, ServiceEntite};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::OccurredAt;

/// Vrai si `t` est une commande que l'entité sert. Un autre type de l'entité (commande d'une story à
/// venir, fait) n'est pas pris : la route le refuse sans rien écrire.
#[must_use]
pub const fn prend(t: contrat::TypeMessage) -> bool {
    entite_application::portees::acte_de(t).is_some()
}

/// L'entrée de l'entité : les cas d'usage, vus par la route des commandes.
pub struct EntreeEntite {
    service: Arc<ServiceEntite>,
}

impl std::fmt::Debug for EntreeEntite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntreeEntite").finish_non_exhaustive()
    }
}

impl EntreeEntite {
    #[must_use]
    pub const fn new(service: Arc<ServiceEntite>) -> Self {
        Self { service }
    }

    /// Construit la commande d'un émetteur vérifié (son habilitation est déjà déposée sous son
    /// `jti`), la traite et rend son accusé.
    ///
    /// # Errors
    /// Le code de refus du contrat ([`ErreurCommande::code`]), ou `None` pour une panne technique :
    /// l'adaptateur répond alors 500 sans corps.
    pub async fn executer(
        &self,
        commande: contrat::Commande,
        emetteur: Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let recue = CommandeRecue::depuis_contrat(commande, emetteur, maintenant, trace)
            .map_err(ErreurCommande::code)?;
        self.service
            .executer(recue)
            .await
            .map_err(ErreurCommande::code)
    }
}
