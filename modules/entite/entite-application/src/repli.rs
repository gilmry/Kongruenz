//! Des entrées d'audit aux faits du domaine : l'état d'une entité est le repli de ses faits audités
//! (ADR-011). Qui consent vient de l'enveloppe, jamais de la charge.
//!
//! La charge d'un fait est celle de la commande qui l'a causé : elle se relit comme une charge du
//! contrat, dont le type du fait doit être celui attendu (SEC-021), puis se convertit dans les types
//! fermés du domaine.

use entite_domain::{
    AdministrateurInitial, Constitution, Entite, EntiteId, FaitEntite, Forme, MandatId, OrganeId,
    Pays, QualiteId, TypeForme, TypeOrgane,
};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::habilitation::Niveau;
use uuid::Uuid;

use crate::ErreurCommande;
use crate::commande::uuid;

/// Le plafond proposé, au type du noyau.
#[must_use]
pub fn plafond(p: contrat::Plafond) -> Niveau {
    Niveau(p.into())
}

const fn forme(f: &contrat::Forme) -> Forme {
    Forme {
        pays: match f.pays {
            contrat::Pays::Be => Pays::Be,
        },
        type_forme: match f.type_forme {
            contrat::TypeForme::Asbl => TypeForme::Asbl,
        },
    }
}

const fn type_organe(t: contrat::TypeOrgane) -> TypeOrgane {
    match t {
        contrat::TypeOrgane::AssembleeGenerale => TypeOrgane::AssembleeGenerale,
        contrat::TypeOrgane::OrganeAdministration => TypeOrgane::OrganeAdministration,
    }
}

fn personne(p: &contrat::Personne) -> Result<ActeurId, ErreurCommande> {
    ActeurId::try_from(p.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)
}

/// La constitution proposée, aux types du domaine.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] (identifiant hors forme).
pub fn constitution(
    c: &contrat::ChargeProposerConstitution,
) -> Result<Constitution, ErreurCommande> {
    Ok(Constitution {
        forme: forme(&c.forme),
        plafond: plafond(c.plafond),
        fondateurs: Vec::from(c.fondateurs.clone())
            .iter()
            .map(personne)
            .collect::<Result<_, _>>()?,
        assemblee_generale: OrganeId::from_uuid(uuid(&c.organes.assemblee_generale)?),
        organe_administration: OrganeId::from_uuid(uuid(&c.organes.organe_administration)?),
        organe_designe: type_organe(c.organe_designe),
        qualites: Vec::from(c.qualites.clone())
            .iter()
            .map(|q| uuid(q).map(QualiteId::from_uuid))
            .collect::<Result<_, _>>()?,
        administrateurs_initiaux: Vec::from(c.administrateurs_initiaux.clone())
            .iter()
            .map(|a| {
                Ok(AdministrateurInitial {
                    personne: personne(&a.personne)?,
                    mandat_id: MandatId::from_uuid(uuid(&a.mandat_id)?),
                })
            })
            .collect::<Result<_, ErreurCommande>>()?,
    })
}

/// Le fait d'une entité porté par une entrée.
///
/// # Errors
/// Charge qui ne se relit pas, ou qui n'est pas celle du type du fait.
fn fait_entite(e: &EntreeAudit) -> Result<FaitEntite, ErreurCommande> {
    use contrat::{Charge as C, TypeMessage as T};
    let charge = serde_json::from_slice(&e.charge).map_err(|_| ErreurCommande::ChaineIllisible)?;
    match (T::depuis_noyau(e.enveloppe.type_message()), charge) {
        (Some(T::EntiteConstitutionProposee), C::ProposerConstitution(c)) => {
            Ok(FaitEntite::ConstitutionProposee {
                entite_id: EntiteId::from_uuid(uuid(&c.entite_id)?),
                constitution: constitution(&c)?,
            })
        }
        (Some(T::EntiteConstitutionConsentie), C::ConsentirConstitution(c)) => {
            Ok(FaitEntite::ConstitutionConsentie {
                entite_id: EntiteId::from_uuid(uuid(&c.entite_id)?),
                fondateur: e.enveloppe.acteur().clone(),
            })
        }
        _ => Err(ErreurCommande::ChaineIllisible),
    }
}

/// L'entité `id`, repliée depuis les entrées de son flux.
///
/// # Errors
/// [`ErreurCommande::ChaineIllisible`] si une entrée ne se relit pas ou ne se replie pas : une panne,
/// jamais un refus.
pub fn entite(id: Uuid, entrees: &[EntreeAudit]) -> Result<Option<Entite>, ErreurCommande> {
    let faits: Vec<_> = entrees
        .iter()
        .map(fait_entite)
        .collect::<Result<_, _>>()
        .map_err(|_| ErreurCommande::ChaineIllisible)?;
    Entite::replier(EntiteId::from_uuid(id), &faits).map_err(|_| ErreurCommande::ChaineIllisible)
}
