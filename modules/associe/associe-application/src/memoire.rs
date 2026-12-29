//! Journal d'audit en mémoire du processus, pour les tests et le développement.
//!
//! Il tient lieu du magasin PostgreSQL du noyau (story 1.7), avec les mêmes règles : ajout seul,
//! version suivante exigée, commande marquée dans la même section critique que l'ajout.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::event_store::{StreamId, Version};
use kongruenz_kernel::faits::MessageTraite;

use crate::ports::{ErreurJournal, JournalAudit};

#[derive(Debug, Default)]
struct Etat {
    /// Toutes les entrées ; la séquence d'une entrée est son rang + 1.
    entrees: Vec<EntreeAudit>,
    /// Rangs des entrées de chaque flux, dans l'ordre des versions.
    par_flux: HashMap<StreamId, Vec<usize>>,
    traites: HashMap<MessageId, Vec<u8>>,
}

/// Journal en mémoire.
#[derive(Debug, Default)]
pub struct JournalAuditMemoire {
    etat: Mutex<Etat>,
}

impl JournalAuditMemoire {
    /// Un journal vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Simule une retouche faite **directement en base** par un administrateur (DoD-1) : elle
    /// contourne l'ajout seul, comme le ferait un `UPDATE` hors application. Rend `false` si la
    /// séquence n'existe pas. Sert les tests de rupture de chaîne ; l'adaptateur PostgreSQL n'a
    /// pas d'équivalent (le rôle applicatif n'y a pas le droit `UPDATE`).
    pub fn retoucher_en_base(&self, sequence: u64, f: impl FnOnce(&mut EntreeAudit)) -> bool {
        let mut e = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        let rang = usize::try_from(sequence)
            .ok()
            .and_then(|s| s.checked_sub(1));
        rang.and_then(|r| e.entrees.get_mut(r))
            .is_some_and(|entree| {
                f(entree);
                true
            })
    }

    /// Nombre d'entrées.
    #[must_use]
    pub fn len(&self) -> usize {
        self.etat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entrees
            .len()
    }

    /// Vrai si le journal est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait]
impl JournalAudit for JournalAuditMemoire {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        let e = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(e.par_flux
            .get(flux)
            .map(|rangs| rangs.iter().map(|r| e.entrees[*r].clone()).collect())
            .unwrap_or_default())
    }

    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal> {
        Ok(self
            .etat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .traites
            .get(&commande)
            .cloned())
    }

    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurJournal> {
        let mut e = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        let flux = entree.flux();
        let derniere = e
            .par_flux
            .get(&flux)
            .and_then(|rangs| rangs.last())
            .map_or(Version::INITIAL, |r| e.entrees[*r].version());
        if entree.version() != derniere.next() {
            return Err(ErreurJournal::ConflitDeVersion);
        }
        if e.traites.contains_key(&traite.message_id) {
            return Err(ErreurJournal::DejaTraite);
        }
        let rang = e.entrees.len();
        e.entrees.push(entree);
        e.par_flux.entry(flux).or_default().push(rang);
        e.traites.insert(traite.message_id, traite.resultat);
        drop(e);
        Ok(rang as u64 + 1)
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurJournal> {
        let mut e = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        if e.traites.contains_key(&traite.message_id) {
            return Err(ErreurJournal::DejaTraite);
        }
        e.traites.insert(traite.message_id, traite.resultat);
        drop(e);
        Ok(())
    }

    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        let e = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        let debut = usize::try_from(apres).unwrap_or(usize::MAX);
        Ok(e.entrees
            .iter()
            .enumerate()
            .skip(debut)
            .take(limite)
            .map(|(r, entree)| (r as u64 + 1, entree.clone()))
            .collect())
    }
}
