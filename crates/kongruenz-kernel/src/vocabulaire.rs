//! Quatre vocabulaires et charges fermées (FR-005, lot 3).
//!
//! Chaque type de message appartient à **exactement un** vocabulaire. La table qui le dit est
//! écrite une seule fois, par le module qui possède les types (pour la tranche : le crate
//! `kongruenz-contrat`, en attendant `associe-domain`) ; le noyau ne connaît aucun type métier,
//! il fournit la table et ses refus.
//!
//! [`Charge`] est le trait des charges fermées. Un vrai trait scellé ne peut pas être implémenté
//! hors du noyau ; les charges du rôle d'associé vivent hors du noyau. La fermeture est donc
//! tenue par la forme (`deny_unknown_fields`, énumérations) et par les tests de contrat, pas par
//! le compilateur : écart consigné (`docs/pilotage/attente-noyau.md`, A-1).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::num::NonZeroU64;

use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::enveloppe::{Enveloppe, TypeMessage, Vocabulaire};

/// Une charge fermée : sérialisable, relue sans champ inconnu, et qui sait de quel type elle est.
pub trait Charge: Serialize + DeserializeOwned + Debug + Clone + Send + Sync + 'static {
    /// Vrai si cette charge est celle du type `type_message` (nom qualifié, toute version).
    fn convient_a(&self, type_message: &TypeMessage) -> bool;
}

/// Refus d'un message par la table des vocabulaires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurVocabulaire {
    #[error("type de message inconnu")]
    TypeInconnu,
    #[error("version de type inconnue")]
    VersionInconnue,
    #[error("vocabulaire incompatible avec le type")]
    VocabulaireIncompatible,
    #[error("charge d'un autre type")]
    ChargeIncompatible,
}

/// Table mal écrite : refusée à la construction, jamais au traitement.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurTable {
    #[error("type {0} déclaré deux fois")]
    Doublon(String),
    #[error("type {0} rangé dans deux vocabulaires")]
    DeuxVocabulaires(String),
    #[error("type parent inconnu : {0}")]
    ParentInconnu(String),
    #[error("type {0} : parent hors de sa chaîne ou de son genre")]
    ParentHorsChaine(String),
}

/// Type parent fermé d'un type de message, à la manière de schema.org : un lecteur qui ne connaît
/// pas le type précis comprend au moins son parent.
///
/// Un parent par chaîne (ADCON, OPCON) et par genre (commande, événement). Les noms sont une
/// hypothèse `[à confirmer]` (exigence du PO du 2026-12-12, A-7) ; ils ne sont pas portés par
/// l'enveloppe ni par le contrat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeParent {
    /// `kongruenz.adcon.Commande`.
    AdconCommande,
    /// `kongruenz.adcon.Evenement`.
    AdconEvenement,
    /// `kongruenz.opcon.Commande`.
    OpconCommande,
    /// `kongruenz.opcon.Evenement`.
    OpconEvenement,
}

impl TypeParent {
    /// Les quatre parents fermés.
    pub const TOUS: [Self; 4] = [
        Self::AdconCommande,
        Self::AdconEvenement,
        Self::OpconCommande,
        Self::OpconEvenement,
    ];

    /// Nom qualifié du parent, au format `module.agrégat.Nom`.
    #[must_use]
    pub const fn nom(self) -> &'static str {
        match self {
            Self::AdconCommande => "kongruenz.adcon.Commande",
            Self::AdconEvenement => "kongruenz.adcon.Evenement",
            Self::OpconCommande => "kongruenz.opcon.Commande",
            Self::OpconEvenement => "kongruenz.opcon.Evenement",
        }
    }

    /// Le vocabulaire (chaîne et genre) que ce parent couvre.
    #[must_use]
    pub const fn vocabulaire(self) -> Vocabulaire {
        match self {
            Self::AdconCommande => Vocabulaire::AdconCommande,
            Self::AdconEvenement => Vocabulaire::AdconEvenement,
            Self::OpconCommande => Vocabulaire::OpconCommande,
            Self::OpconEvenement => Vocabulaire::OpconEvenement,
        }
    }

    /// Le parent canonique d'un vocabulaire.
    #[must_use]
    pub const fn de(v: Vocabulaire) -> Self {
        match v {
            Vocabulaire::AdconCommande => Self::AdconCommande,
            Vocabulaire::AdconEvenement => Self::AdconEvenement,
            Vocabulaire::OpconCommande => Self::OpconCommande,
            Vocabulaire::OpconEvenement => Self::OpconEvenement,
        }
    }
}

impl TryFrom<&str> for TypeParent {
    type Error = ErreurTable;

    fn try_from(nom: &str) -> Result<Self, Self::Error> {
        Self::TOUS
            .into_iter()
            .find(|p| p.nom() == nom)
            .ok_or_else(|| ErreurTable::ParentInconnu(nom.to_owned()))
    }
}

/// Table type → vocabulaire, versions connues comprises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableVocabulaires {
    par_nom: BTreeMap<String, (Vocabulaire, BTreeSet<NonZeroU64>)>,
    parents: BTreeMap<String, TypeParent>,
}

impl TableVocabulaires {
    /// Construit la table, chaque type sous le parent canonique de son vocabulaire.
    ///
    /// # Errors
    /// [`ErreurTable`] si la table n'est pas une fonction type → vocabulaire.
    pub fn new(
        entrees: impl IntoIterator<Item = (TypeMessage, Vocabulaire)>,
    ) -> Result<Self, ErreurTable> {
        Self::avec_parents(entrees.into_iter().map(|(t, v)| (t, v, TypeParent::de(v))))
    }

    /// Construit la table avec le parent déclaré de chaque type.
    ///
    /// Refuse un type déclaré deux fois, rangé dans deux vocabulaires, ou dont le parent n'est
    /// pas de sa chaîne et de son genre.
    ///
    /// # Errors
    /// [`ErreurTable`] si la table n'est pas une fonction type → (vocabulaire, parent).
    pub fn avec_parents(
        entrees: impl IntoIterator<Item = (TypeMessage, Vocabulaire, TypeParent)>,
    ) -> Result<Self, ErreurTable> {
        let mut par_nom: BTreeMap<String, (Vocabulaire, BTreeSet<NonZeroU64>)> = BTreeMap::new();
        let mut parents = BTreeMap::new();
        for (t, v, parent) in entrees {
            let nom = t.nom_qualifie();
            if parent.vocabulaire() != v {
                return Err(ErreurTable::ParentHorsChaine(nom));
            }
            let entree = par_nom
                .entry(nom.clone())
                .or_insert_with(|| (v, BTreeSet::new()));
            if entree.0 != v {
                return Err(ErreurTable::DeuxVocabulaires(nom));
            }
            if !entree.1.insert(t.version) {
                return Err(ErreurTable::Doublon(t.to_string()));
            }
            parents.insert(nom, parent);
        }
        Ok(Self { par_nom, parents })
    }

    /// Le type parent d'un type connu, à sa version.
    ///
    /// # Errors
    /// [`ErreurVocabulaire::TypeInconnu`] ou [`ErreurVocabulaire::VersionInconnue`].
    pub fn parent(&self, t: &TypeMessage) -> Result<TypeParent, ErreurVocabulaire> {
        self.vocabulaire(t)?;
        self.parents
            .get(&t.nom_qualifie())
            .copied()
            .ok_or(ErreurVocabulaire::TypeInconnu)
    }

    /// Le vocabulaire d'un type connu, à sa version.
    ///
    /// # Errors
    /// [`ErreurVocabulaire::TypeInconnu`] ou [`ErreurVocabulaire::VersionInconnue`].
    pub fn vocabulaire(&self, t: &TypeMessage) -> Result<Vocabulaire, ErreurVocabulaire> {
        let (v, versions) = self
            .par_nom
            .get(&t.nom_qualifie())
            .ok_or(ErreurVocabulaire::TypeInconnu)?;
        if versions.contains(&t.version) {
            Ok(*v)
        } else {
            Err(ErreurVocabulaire::VersionInconnue)
        }
    }

    /// Vérifie qu'un type est connu et présenté sous son vocabulaire.
    ///
    /// # Errors
    /// Type ou version inconnus ; vocabulaire déclaré différent de celui de la table.
    pub fn verifier(&self, t: &TypeMessage, declare: Vocabulaire) -> Result<(), ErreurVocabulaire> {
        if self.vocabulaire(t)? == declare {
            Ok(())
        } else {
            Err(ErreurVocabulaire::VocabulaireIncompatible)
        }
    }

    /// Vérifie une enveloppe et sa charge : type connu, vocabulaire juste, charge du même type.
    ///
    /// # Errors
    /// Ceux de [`Self::verifier`], et [`ErreurVocabulaire::ChargeIncompatible`].
    pub fn verifier_message<C: Charge>(
        &self,
        enveloppe: &Enveloppe,
        charge: &C,
    ) -> Result<(), ErreurVocabulaire> {
        self.verifier(enveloppe.type_message(), enveloppe.vocabulaire())?;
        if charge.convient_a(enveloppe.type_message()) {
            Ok(())
        } else {
            Err(ErreurVocabulaire::ChargeIncompatible)
        }
    }

    /// Nombre de types (toutes versions confondues).
    #[must_use]
    pub fn len(&self) -> usize {
        self.par_nom.len()
    }

    /// Vrai si la table est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.par_nom.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enveloppe::{NomType, Segment};

    fn t(agregat: &str, nom: &str, version: u64) -> TypeMessage {
        TypeMessage::new(
            Segment::try_from("essai").unwrap(),
            Segment::try_from(agregat).unwrap(),
            NomType::try_from(nom).unwrap(),
            NonZeroU64::new(version).unwrap(),
        )
    }

    fn table() -> TableVocabulaires {
        TableVocabulaires::new([
            (t("a", "Faire", 1), Vocabulaire::AdconCommande),
            (t("a", "Fait", 1), Vocabulaire::AdconEvenement),
            (t("a", "Fait", 2), Vocabulaire::AdconEvenement),
            (t("b", "Signaler", 1), Vocabulaire::OpconCommande),
            (t("b", "Signale", 1), Vocabulaire::OpconEvenement),
        ])
        .unwrap()
    }

    // @happy — chaque type connu rend son vocabulaire, à chacune de ses versions.
    #[test]
    fn chaque_type_rend_son_vocabulaire() {
        let tb = table();
        assert_eq!(tb.len(), 4);
        assert_eq!(
            tb.vocabulaire(&t("a", "Fait", 2)),
            Ok(Vocabulaire::AdconEvenement)
        );
        assert_eq!(
            tb.verifier(&t("b", "Signale", 1), Vocabulaire::OpconEvenement),
            Ok(())
        );
    }

    // @negative — type inconnu, version inconnue.
    #[test]
    fn type_et_version_inconnus_refuses() {
        let tb = table();
        assert_eq!(
            tb.vocabulaire(&t("a", "Defaire", 1)),
            Err(ErreurVocabulaire::TypeInconnu)
        );
        assert_eq!(
            tb.vocabulaire(&t("a", "Faire", 2)),
            Err(ErreurVocabulaire::VersionInconnue)
        );
    }

    // @negative — un type rangé dans deux vocabulaires, ou déclaré deux fois : table refusée.
    #[test]
    fn une_table_qui_n_est_pas_une_fonction_est_refusee() {
        assert!(matches!(
            TableVocabulaires::new([
                (t("a", "Fait", 1), Vocabulaire::AdconEvenement),
                (t("a", "Fait", 2), Vocabulaire::OpconEvenement),
            ]),
            Err(ErreurTable::DeuxVocabulaires(_))
        ));
        assert!(matches!(
            TableVocabulaires::new([
                (t("a", "Fait", 1), Vocabulaire::AdconEvenement),
                (t("a", "Fait", 1), Vocabulaire::AdconEvenement),
            ]),
            Err(ErreurTable::Doublon(_))
        ));
    }

    // @security — un événement OPCON présenté comme ADCON est refusé.
    #[test]
    fn evenement_opcon_presente_comme_adcon_refuse() {
        assert_eq!(
            table().verifier(&t("b", "Signale", 1), Vocabulaire::AdconEvenement),
            Err(ErreurVocabulaire::VocabulaireIncompatible)
        );
        assert_eq!(
            table().verifier(&t("a", "Faire", 1), Vocabulaire::OpconCommande),
            Err(ErreurVocabulaire::VocabulaireIncompatible)
        );
    }

    // @happy — chaque type a un parent, de sa chaîne et de son genre, à chacune de ses versions.
    #[test]
    fn chaque_type_a_un_parent_de_sa_chaine() {
        let tb = table();
        for (ty, v) in [
            (t("a", "Faire", 1), Vocabulaire::AdconCommande),
            (t("a", "Fait", 2), Vocabulaire::AdconEvenement),
            (t("b", "Signaler", 1), Vocabulaire::OpconCommande),
            (t("b", "Signale", 1), Vocabulaire::OpconEvenement),
        ] {
            let p = tb.parent(&ty).unwrap();
            assert_eq!(p.vocabulaire(), v);
            assert_eq!(p.vocabulaire().est_commande(), v.est_commande());
        }
        assert_eq!(
            tb.parent(&t("a", "Rien", 1)),
            Err(ErreurVocabulaire::TypeInconnu)
        );
        assert_eq!(
            tb.parent(&t("a", "Fait", 3)),
            Err(ErreurVocabulaire::VersionInconnue)
        );
    }

    // @negative — un parent inconnu est refusé ; les quatre noms connus se relisent.
    #[test]
    fn parent_inconnu_refuse() {
        for p in TypeParent::TOUS {
            assert_eq!(TypeParent::try_from(p.nom()), Ok(p));
        }
        for nom in ["kongruenz.adcon.Inconnu", "", "kongruenz.adcon.commande"] {
            assert_eq!(
                TypeParent::try_from(nom),
                Err(ErreurTable::ParentInconnu(nom.to_owned()))
            );
        }
    }

    // @security — un parent d'une autre chaîne ou d'un autre genre : table refusée.
    #[test]
    fn parent_hors_chaine_ou_genre_refuse() {
        for parent in [TypeParent::OpconEvenement, TypeParent::AdconCommande] {
            assert_eq!(
                TableVocabulaires::avec_parents([(
                    t("a", "Fait", 1),
                    Vocabulaire::AdconEvenement,
                    parent
                )]),
                Err(ErreurTable::ParentHorsChaine("essai.a.Fait".to_owned()))
            );
        }
        let tb = TableVocabulaires::avec_parents([(
            t("a", "Fait", 1),
            Vocabulaire::AdconEvenement,
            TypeParent::AdconEvenement,
        )])
        .unwrap();
        assert_eq!(
            tb.parent(&t("a", "Fait", 1)),
            Ok(TypeParent::AdconEvenement)
        );
    }
}
