//! La table des actes de l'entité : **le** seul point où vivront les règles du domaine
//! (architecture § 2.3).
//!
//! Sur le modèle de `deploiement-domain`. Une ligne par acte : natures
//! admises, effet selon la situation, source.
//!
//! Story E1.1, rouge : la table est vide, donc rien n'est admis ni exigé.

use kongruenz_kernel::enveloppe::NatureActeur;

use crate::ErreurDomaine;

/// Un acte sur une entité : une commande du contrat. Une story d'acte ajoute les siens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Acte {
    ProposerConstitution,
    ConsentirConstitution,
}

impl Acte {
    /// Les actes servis.
    pub const TOUS: [Self; 2] = [Self::ProposerConstitution, Self::ConsentirConstitution];
}

/// La situation d'une entité, vue depuis l'acte reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Situation {
    /// Aucun fait sous cet identifiant.
    Absente,
    EnConstitution,
    Constituee,
}

impl Situation {
    /// Les trois situations.
    pub const TOUTES: [Self; 3] = [Self::Absente, Self::EnConstitution, Self::Constituee];
}

/// L'effet d'un acte dans une situation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effet {
    /// Un nouveau fait, si les gardes passent.
    Enregistrer,
    /// Aucun fait : l'acte est déjà tenu (si les gardes passent).
    SansEffet,
    /// Refus, sans juger les gardes.
    Refuser(ErreurDomaine),
}

/// Une ligne de la table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regle {
    pub acte: Acte,
    pub natures: &'static [NatureActeur],
    pub effets: [(Situation, Effet); 3],
    pub source: &'static str,
}

/// La table, une ligne par acte.
pub const TABLE_DES_ACTES: &[Regle] = &[];

/// Vrai si l'acte n'est admis que d'une personne : le cas d'usage en tire l'exigence
/// `personne_seulement` du noyau (I-1, ADR-012), sans la recopier.
#[must_use]
pub const fn exige_personne(_acte: Acte) -> bool {
    false
}
