//! Des entrées d'audit aux faits du domaine : l'état d'un agrégat est le repli de ses faits
//! audités (ADR-011). L'acteur d'un fait vient de son enveloppe, jamais de sa charge.
//!
//! La charge d'un fait est celle de la commande qui l'a causé `[à confirmer, attente-noyau A-2]` :
//! elle se relit comme une charge du contrat.

use associe_domain::{FaitProposition, MotifObjection, Proposition};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::EntreeAudit;

use crate::ErreurCommande;

/// Le motif du domaine d'un motif du contrat.
#[must_use]
pub const fn motif(m: contrat::Motif) -> MotifObjection {
    match m {
        contrat::Motif::Alterite => MotifObjection::Alterite,
        contrat::Motif::Reversibilite => MotifObjection::Reversibilite,
        contrat::Motif::Doctrine => MotifObjection::Doctrine,
    }
}

/// Le type de transport d'une entrée.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si le type n'est pas l'un des dix.
pub fn type_de(e: &EntreeAudit) -> Result<contrat::TypeMessage, ErreurCommande> {
    contrat::TypeMessage::depuis_noyau(e.enveloppe.type_message())
        .ok_or(ErreurCommande::ChaineIllisible)
}

/// La charge d'une entrée.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si la charge ne se relit pas.
pub fn charge_de(e: &EntreeAudit) -> Result<contrat::Charge, ErreurCommande> {
    serde_json::from_slice(&e.charge).map_err(|_| ErreurCommande::ChaineIllisible)
}

/// Le fait d'une proposition porté par une entrée.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si l'entrée n'est pas un fait de proposition lisible.
pub fn fait_proposition(e: &EntreeAudit) -> Result<FaitProposition, ErreurCommande> {
    let associe = e.enveloppe.acteur().clone();
    match (type_de(e)?, charge_de(e)?) {
        (contrat::TypeMessage::RfcProposee, contrat::Charge::Proposer(_)) => {
            Ok(FaitProposition::Proposee)
        }
        (contrat::TypeMessage::RfcConsentementDonne, contrat::Charge::Consentir(_)) => {
            Ok(FaitProposition::ConsentementDonne { associe })
        }
        (contrat::TypeMessage::RfcObjectionLevee, contrat::Charge::Objecter(c)) => {
            Ok(FaitProposition::ObjectionLevee {
                associe,
                motif: motif(c.motif),
            })
        }
        _ => Err(ErreurCommande::ChaineIllisible),
    }
}

/// La proposition repliée depuis les entrées de son flux.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si une entrée ne se relit pas ou ne se replie pas.
pub fn proposition(entrees: &[EntreeAudit]) -> Result<Option<Proposition>, ErreurCommande> {
    let faits = entrees
        .iter()
        .map(fait_proposition)
        .collect::<Result<Vec<_>, _>>()?;
    Proposition::replier(&faits).map_err(|_| ErreurCommande::ChaineIllisible)
}
