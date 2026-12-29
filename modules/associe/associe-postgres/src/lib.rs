//! # associe-postgres
//!
//! Le port [`JournalAudit`] du rôle d'associé sur le magasin d'audit PostgreSQL du noyau
//! ([`MagasinAuditPostgres`], story 1.7 ; story 4.5b, attente-4.5 E-1). Il ne décide rien :
//! - l'entrée et le marquage de la commande s'écrivent dans **une** transaction, sous le rôle
//!   applicatif (ajout seul, ADR-011) ; la séquence globale vient de la base (migration 0002) ;
//! - ce que le cas d'usage garde d'une commande traitée (son accusé et son origine) s'écrit et se
//!   relit tel quel dans `messages_traites.resultat` ; lui seul le juge (FR-002, SEC-011) ;
//! - toute panne ou ligne illisible est `Indisponible` : jamais un accord.

use associe_application::{ErreurJournal, JournalAudit};
use async_trait::async_trait;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::{ErreurMagasin, LectureAudit, MessageTraite, MessagesTraites};
use kongruenz_postgres::MagasinAuditPostgres;

const fn depuis(e: &ErreurMagasin) -> ErreurJournal {
    match e {
        ErreurMagasin::ConflitDeVersion { .. } => ErreurJournal::ConflitDeVersion,
        ErreurMagasin::DejaTraite => ErreurJournal::DejaTraite,
        ErreurMagasin::Indisponible | ErreurMagasin::Illisible => ErreurJournal::Indisponible,
    }
}

/// Le journal de l'associé sur PostgreSQL.
#[derive(Debug, Clone)]
pub struct JournalPostgres {
    magasin: MagasinAuditPostgres,
}

impl JournalPostgres {
    #[must_use]
    pub const fn new(magasin: MagasinAuditPostgres) -> Self {
        Self { magasin }
    }
}

#[async_trait]
impl JournalAudit for JournalPostgres {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        self.magasin.charger(flux).await.map_err(|e| depuis(&e))
    }

    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal> {
        self.magasin
            .deja_traite(commande)
            .await
            .map_err(|e| depuis(&e))
    }

    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurJournal> {
        self.magasin
            .ajouter_rang(entree, traite)
            .await
            .map_err(|e| depuis(&e))
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurJournal> {
        self.magasin.marquer(traite).await.map_err(|e| depuis(&e))
    }

    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        self.magasin
            .lire_depuis(apres, limite)
            .await
            .map_err(|e| depuis(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::event_store::Version;

    // @negative — chaque erreur du magasin a sa traduction ; une ligne illisible n'est pas un
    // doublon.
    #[test]
    fn erreurs_traduites() {
        assert_eq!(
            depuis(&ErreurMagasin::ConflitDeVersion {
                attendue: Version(2),
                recue: Version(3)
            }),
            ErreurJournal::ConflitDeVersion
        );
        assert_eq!(
            depuis(&ErreurMagasin::DejaTraite),
            ErreurJournal::DejaTraite
        );
        assert_eq!(
            depuis(&ErreurMagasin::Illisible),
            ErreurJournal::Indisponible
        );
    }
}
