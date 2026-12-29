//! La table des portées de l'entité (architecture § 3) et le fait de chaque commande servie. Une story
//! d'acte ajoute ses lignes ; un type absent d'ici est refusé `type_inconnu`.
//!
//! - `ProposerConstitution`, `ConsentirConstitution` : `entite:constituer`.
//!
//! La règle de nature n'est pas ici : elle se lit dans la table des actes du domaine
//! (`entite_domain::regles::exige_personne`), sans seconde source.

use entite_domain::Acte;
use kongruenz_contrat::TypeMessage as T;

/// Portée des deux actes de constitution.
pub const PORTEE_CONSTITUER: &str = "entite:constituer";
/// Portée de la proposition d'une décision.
pub const PORTEE_PROPOSER: &str = "entite:proposer";
/// Portée d'une voix.
pub const PORTEE_VOTER: &str = "entite:voter";
/// Portée du constat d'un résultat.
pub const PORTEE_CONSTATER: &str = "entite:constater";

/// L'acte du domaine d'un type de commande ; `None` pour un fait, une commande de l'entité pas encore
/// servie ou un type d'un autre module.
#[must_use]
pub const fn acte_de(t: T) -> Option<Acte> {
    match t {
        T::EntiteProposerConstitution => Some(Acte::ProposerConstitution),
        T::EntiteConsentirConstitution => Some(Acte::ConsentirConstitution),
        T::EntiteProposerDecision => Some(Acte::ProposerDecision),
        T::EntiteVoter => Some(Acte::Voter),
        T::EntiteConstaterResultat => Some(Acte::ConstaterResultat),
        _ => None,
    }
}

/// Le type du fait que produit un acte (une commande → un fait).
#[must_use]
pub const fn fait_de(acte: Acte) -> T {
    match acte {
        Acte::ProposerConstitution => T::EntiteConstitutionProposee,
        Acte::ConsentirConstitution => T::EntiteConstitutionConsentie,
        Acte::ProposerDecision => T::EntiteDecisionProposee,
        Acte::Voter => T::EntiteVoixExprimee,
        Acte::ConstaterResultat => T::EntiteResultatConstate,
    }
}

/// La portée qu'exige un acte.
#[must_use]
pub const fn portee_exigee(acte: Acte) -> &'static str {
    match acte {
        Acte::ProposerConstitution | Acte::ConsentirConstitution => PORTEE_CONSTITUER,
        Acte::ProposerDecision => PORTEE_PROPOSER,
        Acte::Voter => PORTEE_VOTER,
        Acte::ConstaterResultat => PORTEE_CONSTATER,
    }
}
