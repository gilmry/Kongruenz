//! La décision d'organe : ce qu'on propose à un organe, et les voix exprimées (architecture § 2.2,
//! § 2.4).
//!
//! Identifiants opaques et valeurs fermées seulement : aucun champ de texte libre (I-16). Aucun quorum,
//! aucune majorité, aucune compétence d'organe n'est jugée ici.

use kongruenz_kernel::enveloppe::ActeurId;
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::ids::AggregateId;

use crate::constitution::{Forme, MandatId, OrganeId, QualiteId};

/// Marqueur de l'identifiant d'une décision.
#[derive(Debug)]
pub struct MarqueDecision;

pub type DecisionId = AggregateId<MarqueDecision>;

/// Ce qui donne voix dans un organe (I-9, QP3) : une qualité de membre à l'assemblée générale, un
/// mandat à l'organe d'administration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Titre {
    QualiteDeMembre(QualiteId),
    Mandat(MandatId),
}

/// Ce sur quoi porte une décision, liste fermée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Objet {
    AdmettreMembre {
        personne: ActeurId,
        qualite_id: QualiteId,
    },
    RetirerMembre {
        qualite_id: QualiteId,
    },
    OuvrirMandat {
        organe_id: OrganeId,
        personne: ActeurId,
        mandat_id: MandatId,
    },
    CloreMandat {
        mandat_id: MandatId,
    },
    ReecrireForme {
        forme: Forme,
    },
    DurcirPlafond {
        organe_id: OrganeId,
        plafond: Niveau,
    },
    /// La décision est son propre effet : ce qu'elle désigne se lit dans la charge auditée, le
    /// domaine n'en juge rien.
    Reference,
}

/// Une décision soumise à un organe, sous un titre qui y donne voix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposition {
    pub decision_id: DecisionId,
    pub organe_id: OrganeId,
    pub titre: Titre,
    pub objet: Objet,
    /// La décision antérieure que celle-ci corrige.
    pub corrige: Option<DecisionId>,
}

/// Valeur d'une voix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValeurVoix {
    Pour,
    Contre,
    Abstention,
}

/// Une voix, exprimée par le fait de version `exprimee_en`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voix {
    pub titre: Titre,
    pub valeur: ValeurVoix,
    pub exprimee_en: Version,
}

/// Résultat constaté par une personne ; jamais calculé des voix (I-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResultatDecision {
    Adoptee,
    Rejetee,
    SansSuite,
}

/// Le constat qui clôt une décision : son résultat, le titre de qui l'a constaté, et la version de
/// son fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constat {
    pub resultat: ResultatDecision,
    pub titre: Titre,
    pub constate_en: Version,
}

/// État d'une décision. Seul un constat la clôt : ni une voix, ni le temps (I-11, I-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDecision {
    Proposee,
    Close(Constat),
}

/// Une décision d'organe, repliée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionOrgane {
    pub decision_id: DecisionId,
    pub organe_id: OrganeId,
    pub objet: Objet,
    pub corrige: Option<DecisionId>,
    pub etat: EtatDecision,
    /// Les voix, dans l'ordre où elles sont exprimées.
    pub voix: Vec<Voix>,
}
