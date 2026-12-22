//! Agrégat `Entite` : une entité, reconstruite par repli de ses faits (ADR-011, ADR-022).
//!
//! Ses fonctions de décision sont ici aussi. Qui consent est l'acteur de l'enveloppe, jamais un champ de la charge :
//! le cas d'usage le lit dans l'audit au repli.
//!
//! Story E1.1, rouge : signatures seules.

use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;

use crate::constitution::{
    Constitution, EntiteId, Forme, MandatId, OrganeId, QualiteId, TypeOrgane,
};
use crate::{Decision, ErreurDomaine, ErreurRepli};

/// Un fait d'une entité, tel que le domaine le replie. `entite_id` est celui de la charge du fait :
/// le repli le confronte à celui du flux (I-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaitEntite {
    /// La structure proposée.
    ConstitutionProposee {
        entite_id: EntiteId,
        constitution: Constitution,
    },
    /// Le consentement de `fondateur`, l'acteur de l'enveloppe.
    ConstitutionConsentie {
        entite_id: EntiteId,
        fondateur: ActeurId,
    },
}

/// Situation d'une entité qui existe (l'absence n'en est pas une : aucune entité n'est rendue).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SituationEntite {
    EnConstitution,
    Constituee,
}

/// Un organe de l'entité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Organe {
    pub organe_id: OrganeId,
    pub type_organe: TypeOrgane,
}

/// Une qualité de membre, ouverte par le fait de version `ouverte_en`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualiteDeMembre {
    pub qualite_id: QualiteId,
    pub personne: ActeurId,
    pub ouverte_en: Version,
}

/// Un mandat dans un organe, ouvert par le fait de version `ouvert_en`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mandat {
    pub mandat_id: MandatId,
    pub organe_id: OrganeId,
    pub personne: ActeurId,
    pub ouvert_en: Version,
}

/// Une entité, repliée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entite {
    id: EntiteId,
    version: Version,
    situation: SituationEntite,
    forme: Forme,
    version_de_forme: u64,
    plafond: Niveau,
    organes: Vec<Organe>,
    organe_designe: TypeOrgane,
    fondateurs: Vec<(ActeurId, bool)>,
    qualites: Vec<QualiteDeMembre>,
    mandats: Vec<Mandat>,
}

impl Entite {
    /// Replie les faits du flux de `entite_id`, dans l'ordre des versions. Aucun fait : aucune
    /// entité.
    ///
    /// # Errors
    /// [`ErreurRepli`] si la suite ne commence pas par une proposition, en contient une seconde,
    /// passe une transition que la table n'enregistre pas, ou porte le fait d'une autre entité.
    pub fn replier<'a>(
        _entite_id: EntiteId,
        _faits: impl IntoIterator<Item = &'a FaitEntite>,
    ) -> Result<Option<Self>, ErreurRepli> {
        Err(ErreurRepli::PasEncoreEcrit)
    }

    /// Proposer une constitution. Le proposant ne consent pas par là : il consent, s'il est cité,
    /// par sa propre commande.
    ///
    /// # Errors
    /// Nature non admise ; entité déjà proposée ; constitution incohérente.
    pub fn proposer_constitution(
        _existante: Option<&Self>,
        _nature: NatureActeur,
        _entite_id: EntiteId,
        _constitution: Constitution,
    ) -> Result<FaitEntite, ErreurDomaine> {
        Err(ErreurDomaine::PasEncoreEcrit)
    }

    /// Consentir à la constitution. Un second consentement du même fondateur est sans effet.
    ///
    /// # Errors
    /// Nature non admise ; entité inconnue ; acteur qui n'est pas un fondateur cité.
    pub const fn consentir_constitution(
        _existante: Option<&Self>,
        _acteur: &ActeurId,
        _nature: NatureActeur,
    ) -> Result<Decision<FaitEntite>, ErreurDomaine> {
        Err(ErreurDomaine::PasEncoreEcrit)
    }

    #[must_use]
    pub const fn entite_id(&self) -> EntiteId {
        self.id
    }

    /// Version courante (celle du dernier fait replié).
    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    pub const fn situation(&self) -> SituationEntite {
        self.situation
    }

    /// Forme courante et sa version (1 à la constitution).
    #[must_use]
    pub const fn forme(&self) -> (Forme, u64) {
        (self.forme, self.version_de_forme)
    }

    /// Plafond de l'entité, relu par le cas d'usage pour `Plafonds.entite` (FR-E20).
    #[must_use]
    pub const fn plafond(&self) -> Niveau {
        self.plafond
    }

    #[must_use]
    pub fn organes(&self) -> &[Organe] {
        &self.organes
    }

    #[must_use]
    pub const fn organe_designe(&self) -> TypeOrgane {
        self.organe_designe
    }

    /// Les fondateurs cités, dans l'ordre de la proposition ; vrai si le fondateur a consenti.
    #[must_use]
    pub fn fondateurs(&self) -> &[(ActeurId, bool)] {
        &self.fondateurs
    }

    #[must_use]
    pub fn qualites(&self) -> &[QualiteDeMembre] {
        &self.qualites
    }

    #[must_use]
    pub fn mandats(&self) -> &[Mandat] {
        &self.mandats
    }
}
