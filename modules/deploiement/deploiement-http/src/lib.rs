//! # deploiement-http
//!
//! Entrée du déploiement consenti (ADR-019, story L.3) par la route des commandes du contrat
//! (`POST /v1/commandes`, ADR-013). Pas de route propre : l'adaptateur HTTP de la tranche vérifie
//! le jeton et la forme, puis aiguille sur le type fermé de la commande ([`prend`]) ; le binaire
//! le branche ici par un pont qui recopie l'émetteur (`apps/kongruenz-monolith/src/aiguillage.rs`).
//! Ce crate ne dépend d'aucun crate de l'associé (attente-l2, L2-7) ; il ne décide rien : il
//! construit la commande, délègue au cas d'usage et rend le code du contrat de chaque refus
//! (contrat 0.4.0 : codes propres au déploiement, attente-l2 L2-5 option 2 décidée par le PO le
//! 2026-12-14 ; attente-l3b, L3b-3). La vue des demandes (story L.3b) est servie par la route de
//! lecture de l'adaptateur HTTP, que le binaire ponte vers `deploiement_application::vue`.

use std::sync::Arc;

use deploiement_application::{CommandeRecue, Emetteur, ErreurCommande, ServiceDeploiement};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::OccurredAt;

/// Vrai si `t` est un type du déploiement (ADR-019 § 1 : quatre commandes et leurs quatre
/// faits).
///
/// Correspondance exhaustive, sans cas par défaut : un type ajouté au contrat ne se range
/// dans aucun module sans décision écrite ici. Un fait soumis comme commande est pris aussi, et
/// refusé par le cas d'usage (`vocabulaire_incompatible`).
#[must_use]
pub const fn prend(t: contrat::TypeMessage) -> bool {
    use contrat::TypeMessage as T;
    match t {
        T::DeploiementDemander
        | T::DeploiementAutoriser
        | T::DeploiementConstaterApplication
        | T::DeploiementConstaterEchec
        | T::DeploiementDemandee
        | T::DeploiementAutorisee
        | T::DeploiementAppliquee
        | T::DeploiementEchouee => true,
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
        | T::EntiteResultatConstate
        | T::RfcProposer
        | T::RfcConsentir
        | T::RfcObjecter
        | T::RfcProposee
        | T::RfcConsentementDonne
        | T::RfcObjectionLevee
        | T::ConflitSignaler
        | T::ConflitDeciderEscalade
        | T::ConflitSignale
        | T::ConflitEscaladeDecidee => false,
    }
}

/// L'entrée du déploiement : les cas d'usage, vus par la route des commandes.
pub struct EntreeDeploiement {
    service: Arc<ServiceDeploiement>,
}

impl std::fmt::Debug for EntreeDeploiement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntreeDeploiement").finish_non_exhaustive()
    }
}

impl EntreeDeploiement {
    #[must_use]
    pub const fn new(service: Arc<ServiceDeploiement>) -> Self {
        Self { service }
    }

    /// Construit la commande d'un émetteur vérifié (son habilitation est déjà déposée sous son
    /// `jti`), la traite et rend son accusé.
    ///
    /// # Errors
    /// Le code de refus du contrat ([`ErreurCommande::code`]), ou `None`
    /// pour une panne technique : l'adaptateur répond alors 500 sans corps.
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

#[cfg(test)]
mod tests {
    use super::*;

    // @security — les huit types du déploiement, et eux seuls, sont pris.
    #[test]
    fn seuls_les_types_du_deploiement_sont_pris() {
        for t in contrat::TypeMessage::DEPLOIEMENT {
            assert!(prend(t), "{t:?}");
        }
        for t in contrat::TypeMessage::ASSOCIE {
            assert!(!prend(t), "{t:?}");
        }
    }
}
