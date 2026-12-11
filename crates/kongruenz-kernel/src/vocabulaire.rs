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
}

/// Table type → vocabulaire, versions connues comprises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableVocabulaires {
    par_nom: BTreeMap<String, (Vocabulaire, BTreeSet<NonZeroU64>)>,
}

impl TableVocabulaires {
    /// Construit la table ; refuse un type déclaré deux fois ou rangé dans deux vocabulaires.
    ///
    /// # Errors
    /// [`ErreurTable`] si la table n'est pas une fonction type → vocabulaire.
    pub fn new(
        entrees: impl IntoIterator<Item = (TypeMessage, Vocabulaire)>,
    ) -> Result<Self, ErreurTable> {
        let mut par_nom: BTreeMap<String, (Vocabulaire, BTreeSet<NonZeroU64>)> = BTreeMap::new();
        for (t, v) in entrees {
            let nom = t.nom_qualifie();
            let entree = par_nom
                .entry(nom.clone())
                .or_insert_with(|| (v, BTreeSet::new()));
            if entree.0 != v {
                return Err(ErreurTable::DeuxVocabulaires(nom));
            }
            if !entree.1.insert(t.version) {
                return Err(ErreurTable::Doublon(t.to_string()));
            }
        }
        Ok(Self { par_nom })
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
}
