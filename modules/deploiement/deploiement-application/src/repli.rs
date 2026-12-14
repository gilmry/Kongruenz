//! Des entrées d'audit aux faits du domaine : l'état d'une demande est le repli de ses faits
//! audités (ADR-011). Le demandeur et sa nature viennent de l'enveloppe, jamais de la charge.
//!
//! La charge d'un fait est celle de la commande qui l'a causé (même convention que l'OS
//! d'associé, attente-noyau A-2) : elle se relit comme une charge du contrat, puis se convertit
//! dans les types fermés du domaine.

use deploiement_domain::{
    Application, Cible, Demande, Environnement, FaitDemande, MotifEchec, Revision, Substrat,
};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::EntreeAudit;

use crate::ErreurCommande;

/// L'application du domaine.
#[must_use]
pub const fn application(a: contrat::Application) -> Application {
    match a {
        contrat::Application::KongruenzTranche => Application::KongruenzTranche,
        contrat::Application::Taginy => Application::Taginy,
        contrat::Application::Carnet => Application::Carnet,
    }
}

/// L'environnement du domaine.
#[must_use]
pub const fn environnement(e: contrat::Environnement) -> Environnement {
    match e {
        contrat::Environnement::Dev => Environnement::Dev,
        contrat::Environnement::Staging => Environnement::Staging,
        contrat::Environnement::Production => Environnement::Production,
    }
}

/// Le substrat du domaine.
#[must_use]
pub const fn substrat(s: contrat::Substrat) -> Substrat {
    match s {
        contrat::Substrat::PosteK3d => Substrat::PosteK3d,
        contrat::Substrat::VpsK3d => Substrat::VpsK3d,
        contrat::Substrat::VpsK3s => Substrat::VpsK3s,
        contrat::Substrat::GrappeK3s => Substrat::GrappeK3s,
        contrat::Substrat::ZonesEclatees => Substrat::ZonesEclatees,
        contrat::Substrat::Federation => Substrat::Federation,
    }
}

/// Le motif d'échec du domaine : la liste fermée du contrat, motif pour motif.
#[must_use]
pub const fn motif(m: contrat::MotifEchec) -> MotifEchec {
    match m {
        contrat::MotifEchec::RevisionIntrouvable => MotifEchec::RevisionIntrouvable,
        contrat::MotifEchec::ReconciliationEchouee => MotifEchec::ReconciliationEchouee,
        contrat::MotifEchec::PointIrreversible => MotifEchec::PointIrreversible,
        contrat::MotifEchec::SubstratDifferent => MotifEchec::SubstratDifferent,
        contrat::MotifEchec::ChaineRompue => MotifEchec::ChaineRompue,
        contrat::MotifEchec::DepotNonConforme => MotifEchec::DepotNonConforme,
    }
}

/// La révision du domaine.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] si elle n'a pas la forme d'un commit complet.
pub fn revision(r: &contrat::Revision) -> Result<Revision, ErreurCommande> {
    Revision::try_from(r.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)
}

/// La cible d'une demande.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] (révision hors forme).
pub fn cible_demandee(c: &contrat::ChargeDemander) -> Result<Cible, ErreurCommande> {
    Ok(Cible {
        application: application(c.application),
        revision: revision(&c.revision)?,
        environnement: environnement(c.environnement),
        substrat: substrat(c.substrat),
    })
}

/// La cible consentie.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] (révision hors forme).
pub fn cible_autorisee(c: &contrat::ChargeAutoriser) -> Result<Cible, ErreurCommande> {
    Ok(Cible {
        application: application(c.application),
        revision: revision(&c.revision)?,
        environnement: environnement(c.environnement),
        substrat: substrat(c.substrat),
    })
}

/// La charge d'une entrée.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si la charge ne se relit pas.
pub fn charge_de(e: &EntreeAudit) -> Result<contrat::Charge, ErreurCommande> {
    serde_json::from_slice(&e.charge).map_err(|_| ErreurCommande::ChaineIllisible)
}

/// Le fait d'une demande porté par une entrée.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si l'entrée n'est pas un fait de demande lisible.
pub fn fait_demande(e: &EntreeAudit) -> Result<FaitDemande, ErreurCommande> {
    use contrat::TypeMessage as T;
    let illisible = |_| ErreurCommande::ChaineIllisible;
    let t = contrat::TypeMessage::depuis_noyau(e.enveloppe.type_message())
        .ok_or(ErreurCommande::ChaineIllisible)?;
    match (t, charge_de(e)?) {
        (T::DeploiementDemandee, contrat::Charge::Demander(c)) => Ok(FaitDemande::Demandee {
            demandeur: e.enveloppe.acteur().clone(),
            nature: e.enveloppe.nature_acteur(),
            cible: cible_demandee(&c).map_err(illisible)?,
        }),
        (T::DeploiementAutorisee, contrat::Charge::Autoriser(c)) => Ok(FaitDemande::Autorisee {
            autorisateur: e.enveloppe.acteur().clone(),
            cible: cible_autorisee(&c).map_err(illisible)?,
        }),
        (T::DeploiementAppliquee, contrat::Charge::ConstaterApplication(c)) => {
            Ok(FaitDemande::Appliquee {
                revision: revision(&c.revision).map_err(illisible)?,
                substrat: substrat(c.substrat),
            })
        }
        (T::DeploiementEchouee, contrat::Charge::ConstaterEchec(c)) => Ok(FaitDemande::Echouee {
            substrat: substrat(c.substrat),
            motif: motif(c.motif),
        }),
        _ => Err(ErreurCommande::ChaineIllisible),
    }
}

/// La demande repliée depuis les entrées de son flux.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si une entrée ne se relit pas ou ne se replie pas.
pub fn demande(entrees: &[EntreeAudit]) -> Result<Option<Demande>, ErreurCommande> {
    let faits = entrees
        .iter()
        .map(fait_demande)
        .collect::<Result<Vec<_>, _>>()?;
    Demande::replier(&faits).map_err(|_| ErreurCommande::ChaineIllisible)
}
