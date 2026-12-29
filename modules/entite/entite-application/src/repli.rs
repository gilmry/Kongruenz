//! Des entrées d'audit aux faits du domaine : l'état d'une entité est le repli de ses faits audités
//! (ADR-011). Qui consent vient de l'enveloppe, jamais de la charge.
//!
//! La charge d'un fait est celle de la commande qui l'a causé : elle se relit comme une charge du
//! contrat, dont le type du fait doit être celui attendu (SEC-021), puis se convertit dans les types
//! fermés du domaine.

use entite_domain::{
    AdministrateurInitial, Constitution, DecisionId, Entite, EntiteId, FaitEntite, Forme, MandatId,
    Objet, OrganeId, Pays, Proposition, QualiteId, ResultatDecision, Titre, TypeForme, TypeOrgane,
    ValeurVoix,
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

/// Le titre cité par une charge.
///
/// # Errors
/// Identifiant hors forme.
pub fn titre(t: &contrat::Titre) -> Result<Titre, ErreurCommande> {
    let id = uuid(&t.id)?;
    Ok(match t.type_titre {
        contrat::TypeTitre::QualiteDeMembre => Titre::QualiteDeMembre(QualiteId::from_uuid(id)),
        contrat::TypeTitre::Mandat => Titre::Mandat(MandatId::from_uuid(id)),
    })
}

/// La valeur d'une voix.
#[must_use]
pub const fn valeur(v: contrat::ValeurVoix) -> ValeurVoix {
    match v {
        contrat::ValeurVoix::Pour => ValeurVoix::Pour,
        contrat::ValeurVoix::Contre => ValeurVoix::Contre,
        contrat::ValeurVoix::Abstention => ValeurVoix::Abstention,
    }
}

/// Le résultat constaté.
#[must_use]
pub const fn resultat(r: contrat::ResultatDecision) -> ResultatDecision {
    match r {
        contrat::ResultatDecision::Adoptee => ResultatDecision::Adoptee,
        contrat::ResultatDecision::Rejetee => ResultatDecision::Rejetee,
        contrat::ResultatDecision::SansSuite => ResultatDecision::SansSuite,
    }
}

/// L'objet d'une décision. Le domaine ne garde rien du texte d'une référence.
fn objet(o: &contrat::ObjetDecision) -> Result<Objet, ErreurCommande> {
    use contrat::ObjetDecision as O;
    Ok(match o {
        O::AdmettreMembre {
            personne: p,
            qualite_id,
        } => Objet::AdmettreMembre {
            personne: personne(p)?,
            qualite_id: QualiteId::from_uuid(uuid(qualite_id)?),
        },
        O::RetirerMembre { qualite_id } => Objet::RetirerMembre {
            qualite_id: QualiteId::from_uuid(uuid(qualite_id)?),
        },
        O::OuvrirMandat {
            organe_id,
            personne: p,
            mandat_id,
        } => Objet::OuvrirMandat {
            organe_id: OrganeId::from_uuid(uuid(organe_id)?),
            personne: personne(p)?,
            mandat_id: MandatId::from_uuid(uuid(mandat_id)?),
        },
        O::CloreMandat { mandat_id } => Objet::CloreMandat {
            mandat_id: MandatId::from_uuid(uuid(mandat_id)?),
        },
        O::ReecrireForme { forme: f } => Objet::ReecrireForme { forme: forme(f) },
        O::DurcirPlafond {
            organe_id,
            plafond: p,
        } => Objet::DurcirPlafond {
            organe_id: OrganeId::from_uuid(uuid(organe_id)?),
            plafond: plafond(*p),
        },
        O::Reference { .. } => Objet::Reference,
    })
}

/// La proposition que porte une charge.
///
/// # Errors
/// Identifiant hors forme.
pub fn proposition(c: &contrat::ChargeProposerDecision) -> Result<Proposition, ErreurCommande> {
    Ok(Proposition {
        decision_id: DecisionId::from_uuid(uuid(&c.decision_id)?),
        organe_id: OrganeId::from_uuid(uuid(&c.organe_id)?),
        titre: titre(&c.titre)?,
        objet: objet(&c.objet)?,
        corrige: c
            .corrige
            .as_ref()
            .map(|d| uuid(d).map(DecisionId::from_uuid))
            .transpose()?,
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
        (Some(T::EntiteDecisionProposee), C::ProposerDecision(c)) => {
            Ok(FaitEntite::DecisionProposee {
                entite_id: EntiteId::from_uuid(uuid(&c.entite_id)?),
                proposition: proposition(&c)?,
            })
        }
        (Some(T::EntiteVoixExprimee), C::Voter(c)) => Ok(FaitEntite::VoixExprimee {
            entite_id: EntiteId::from_uuid(uuid(&c.entite_id)?),
            decision_id: DecisionId::from_uuid(uuid(&c.decision_id)?),
            titre: titre(&c.titre)?,
            valeur: valeur(c.voix),
        }),
        (Some(T::EntiteResultatConstate), C::ConstaterResultat(c)) => {
            Ok(FaitEntite::ResultatConstate {
                entite_id: EntiteId::from_uuid(uuid(&c.entite_id)?),
                decision_id: DecisionId::from_uuid(uuid(&c.decision_id)?),
                titre: titre(&c.titre)?,
                resultat: resultat(c.resultat),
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
