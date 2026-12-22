//! Ce qu'une constitution propose (architecture § 2.2).
//!
//! Identifiants opaques et valeurs fermées, jamais un nom ni un texte libre. Le domaine ne dépend pas du contrat (gate `verify`, V2) : le
//! cas d'usage convertit la charge dans ces types.

use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::ids::AggregateId;

/// Marqueurs des identifiants typés.
#[derive(Debug)]
pub struct MarqueEntite;
#[derive(Debug)]
pub struct MarqueOrgane;
#[derive(Debug)]
pub struct MarqueQualite;
#[derive(Debug)]
pub struct MarqueMandat;

pub type EntiteId = AggregateId<MarqueEntite>;
pub type OrganeId = AggregateId<MarqueOrgane>;
pub type QualiteId = AggregateId<MarqueQualite>;
pub type MandatId = AggregateId<MarqueMandat>;

/// Pays d'une forme juridique, liste fermée (Q10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pays {
    Be,
}

/// Type d'une forme juridique, liste fermée (Q10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeForme {
    Asbl,
}

/// Forme juridique : la structure la nomme, elle n'en juge pas la validité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Forme {
    pub pays: Pays,
    pub type_forme: TypeForme,
}

/// Les deux organes d'une entité, un de chaque (I-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeOrgane {
    AssembleeGenerale,
    OrganeAdministration,
}

/// Un administrateur initial, et l'identifiant du mandat qui s'ouvrira à la constitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdministrateurInitial {
    pub personne: ActeurId,
    pub mandat_id: MandatId,
}

/// La structure proposée. `qualites` suit l'ordre de `fondateurs` (architecture § 9.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constitution {
    pub forme: Forme,
    pub plafond: Niveau,
    pub fondateurs: Vec<ActeurId>,
    pub assemblee_generale: OrganeId,
    pub organe_administration: OrganeId,
    pub organe_designe: TypeOrgane,
    pub qualites: Vec<QualiteId>,
    pub administrateurs_initiaux: Vec<AdministrateurInitial>,
}
