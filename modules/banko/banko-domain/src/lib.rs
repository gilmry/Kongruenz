//! # banko-domain
//!
//! Domaine de **Banko** — banque et comptabilité.
//!
//! Couvre : Plan Comptable Minimum Normalisé (PCMN belge), comptes en
//! partie double, mouvements, rapprochement bancaire, journaux,
//! clôture d'exercice.
//!
//! Bounded Context autonome. Communique avec Koprogo (charges de
//! copropriété) **uniquement** via Application Events sur l'`EventBus`.
//!
//! Squelette — à étoffer.

/// Marker pour l'agrégat `Account`.
pub struct Account;

pub type AccountId = kongruenz_kernel::ids::AggregateId<Account>;
