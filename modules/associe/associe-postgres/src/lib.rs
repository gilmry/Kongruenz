//! # associe-postgres
//!
//! Le port [`JournalAudit`] du rôle d'associé sur le magasin d'audit PostgreSQL du noyau
//! ([`MagasinAuditPostgres`], story 1.7 ; story 4.5b, attente-4.5 E-1). Il ne décide rien :
//! - l'entrée et le marquage de la commande s'écrivent dans **une** transaction, sous le rôle
//!   applicatif (ajout seul, ADR-011) ; la séquence globale vient de la base (migration 0002) ;
//! - l'accusé rendu la première fois est gardé dans `messages_traites.resultat`, en JSON fermé,
//!   et relu tel quel pour un doublon (FR-002, `DoD` 5) ;
//! - toute panne ou ligne illisible est `Indisponible` : jamais un accord.

use associe_application::{Accuse, ErreurJournal, JournalAudit};
use async_trait::async_trait;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::faits::{ErreurMagasin, LectureAudit, MessageTraite, MessagesTraites};
use kongruenz_postgres::MagasinAuditPostgres;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// L'accusé tel qu'il est gardé : aucun champ libre, aucun champ inconnu admis.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AccuseGarde {
    message_id: Uuid,
    fait_id: Uuid,
    flux_type: String,
    flux_id: Uuid,
    version: u64,
    hash_entree: Hash32,
    doublon: bool,
}

/// Les octets gardés d'un accusé.
///
/// # Errors
/// [`ErreurJournal::Indisponible`] si l'accusé ne se sérialise pas.
pub fn garder(a: &Accuse) -> Result<Vec<u8>, ErreurJournal> {
    serde_json::to_vec(&AccuseGarde {
        message_id: a.message_id.0,
        fait_id: a.fait_id.0,
        flux_type: a.flux.aggregate_type.clone(),
        flux_id: a.flux.aggregate_id,
        version: a.version.0,
        hash_entree: a.hash_entree,
        doublon: a.doublon,
    })
    .map_err(|_| ErreurJournal::Indisponible)
}

/// L'accusé relu de ses octets gardés.
///
/// # Errors
/// [`ErreurJournal::Indisponible`] si les octets sont hors forme.
pub fn relire(octets: &[u8]) -> Result<Accuse, ErreurJournal> {
    let g: AccuseGarde = serde_json::from_slice(octets).map_err(|_| ErreurJournal::Indisponible)?;
    Ok(Accuse {
        message_id: MessageId(g.message_id),
        fait_id: MessageId(g.fait_id),
        flux: StreamId::new(g.flux_type, g.flux_id),
        version: Version(g.version),
        hash_entree: g.hash_entree,
        doublon: g.doublon,
    })
}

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

    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Accuse>, ErreurJournal> {
        self.magasin
            .deja_traite(commande)
            .await
            .map_err(|e| depuis(&e))?
            .map(|o| relire(&o))
            .transpose()
    }

    async fn ajouter(
        &self,
        entree: EntreeAudit,
        commande: MessageId,
        accuse: Accuse,
    ) -> Result<u64, ErreurJournal> {
        let traite = MessageTraite {
            message_id: commande,
            resultat: garder(&accuse)?,
        };
        self.magasin
            .ajouter_rang(entree, traite)
            .await
            .map_err(|e| depuis(&e))
    }

    async fn marquer(&self, commande: MessageId, accuse: Accuse) -> Result<(), ErreurJournal> {
        let traite = MessageTraite {
            message_id: commande,
            resultat: garder(&accuse)?,
        };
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
    #![allow(clippy::unwrap_used, reason = "cible de test")]
    use super::*;

    fn accuse() -> Accuse {
        Accuse {
            message_id: MessageId(Uuid::now_v7()),
            fait_id: MessageId(Uuid::now_v7()),
            flux: StreamId::new("associe.rfc".to_owned(), Uuid::now_v7()),
            version: Version(3),
            hash_entree: Hash32([7; 32]),
            doublon: false,
        }
    }

    // @happy — l'accusé gardé se relit à l'identique.
    #[test]
    fn accuse_garde_puis_relu() {
        let a = accuse();
        assert_eq!(relire(&garder(&a).unwrap()).unwrap(), a);
    }

    // @negative @security — octets hors forme ou champ inconnu : indisponible, jamais un accusé.
    #[test]
    fn accuse_hors_forme_refuse() {
        assert_eq!(relire(b"{}"), Err(ErreurJournal::Indisponible));
        let mut v: serde_json::Value = serde_json::from_slice(&garder(&accuse()).unwrap()).unwrap();
        v["commentaire"] = serde_json::Value::from("libre");
        assert_eq!(
            relire(&serde_json::to_vec(&v).unwrap()),
            Err(ErreurJournal::Indisponible)
        );
    }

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
