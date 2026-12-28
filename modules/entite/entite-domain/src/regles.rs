//! La table des actes de l'entité : **le** seul point où vivent les règles du domaine
//! (architecture § 2.3).
//!
//! Sur le modèle de `deploiement-domain`. Une ligne par acte : natures
//! admises, effet selon la situation, gardes, source.

use kongruenz_kernel::enveloppe::NatureActeur;

use crate::ErreurDomaine;

/// Un acte sur une entité : une commande du contrat. Une story d'acte ajoute les siens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Acte {
    ProposerConstitution,
    ConsentirConstitution,
    ProposerDecision,
    Voter,
}

impl Acte {
    /// Les actes servis.
    pub const TOUS: [Self; 4] = [
        Self::ProposerConstitution,
        Self::ConsentirConstitution,
        Self::ProposerDecision,
        Self::Voter,
    ];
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

/// Une garde : ce que l'agrégat vérifie quand la table admet l'acte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Garde {
    /// I-5, I-8, R-7 : la structure proposée ne se contredit pas.
    ConstitutionCoherente,
    /// I-4, R-9 : l'acteur est un fondateur cité.
    FondateurCite,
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
    pub gardes: &'static [Garde],
    pub source: &'static str,
}

/// La table, une ligne par acte.
pub const TABLE_DES_ACTES: &[Regle] = &[
    Regle {
        acte: Acte::ProposerConstitution,
        natures: &[NatureActeur::Personne],
        effets: [
            (Situation::Absente, Effet::Enregistrer),
            (
                Situation::EnConstitution,
                Effet::Refuser(ErreurDomaine::ObjetExistant),
            ),
            (
                Situation::Constituee,
                Effet::Refuser(ErreurDomaine::ObjetExistant),
            ),
        ],
        gardes: &[Garde::ConstitutionCoherente],
        source: "FR-E01 ; I-1, I-5, I-6, I-8 ; R-4, R-6, R-7",
    },
    Regle {
        acte: Acte::ConsentirConstitution,
        natures: &[NatureActeur::Personne],
        effets: [
            (
                Situation::Absente,
                Effet::Refuser(ErreurDomaine::ObjetInconnu),
            ),
            (Situation::EnConstitution, Effet::Enregistrer),
            (Situation::Constituee, Effet::SansEffet),
        ],
        gardes: &[Garde::FondateurCite],
        source: "FR-E01 ; I-1, I-3, I-4 ; R-4, R-8, R-9",
    },
];

/// La ligne d'un acte ; `None` ne peut pas arriver (table exhaustive, testé).
fn regle(acte: Acte) -> Option<&'static Regle> {
    TABLE_DES_ACTES.iter().find(|r| r.acte == acte)
}

/// Juge un acte par la table : nature, puis situation. Rend les gardes que l'agrégat doit encore
/// vérifier ; c'est lui qui distingue ensuite un nouveau fait d'un acte déjà tenu.
///
/// # Errors
/// [`ErreurDomaine::NatureNonAdmise`], aussi pour un acte absent de la table : on refuse plutôt que
/// de paniquer ; le refus de la situation.
pub fn juger(
    acte: Acte,
    nature: NatureActeur,
    situation: Situation,
) -> Result<&'static [Garde], ErreurDomaine> {
    let regle = regle(acte)
        .filter(|r| r.natures.contains(&nature))
        .ok_or(ErreurDomaine::NatureNonAdmise)?;
    match regle.effets.iter().find(|(s, _)| *s == situation) {
        Some((_, Effet::Refuser(e))) => Err(*e),
        Some((_, Effet::Enregistrer | Effet::SansEffet)) => Ok(regle.gardes),
        None => Err(ErreurDomaine::NatureNonAdmise),
    }
}

/// Vrai si l'acte n'est admis que d'une personne : le cas d'usage en tire l'exigence
/// `personne_seulement` du noyau (I-1, ADR-012), sans la recopier.
#[must_use]
pub fn exige_personne(acte: Acte) -> bool {
    regle(acte).is_some_and(|r| r.natures == [NatureActeur::Personne])
}
