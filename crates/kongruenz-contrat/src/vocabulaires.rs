//! Les dix types de la tranche et leur vocabulaire (FR-005, story 1.2) : **le** point où la
//! table type → vocabulaire est écrite, et les conversions vers le noyau, par `match` exhaustifs.
//!
//! Placement : ce crate possède les dix types de transport ; la table vit avec eux en attendant
//! `associe-domain` (épopée 2), qui la reprendra. Le noyau ne dépend jamais de ce crate.
//!
//! Hypothèses marquées :
//! - la ligne `DeciderEscalade` / `EscaladeDecidee` est rangée en ADCON (hypothèse I-3 du PRD :
//!   le rattachement de l'escalade reste à confirmer) ;
//! - la charge d'un événement est celle de la commande qui l'a causé `[à confirmer en épopée 2]` ;
//! - chaque type n'existe qu'en version 1 dans la tranche.

use std::num::NonZeroU64;

use kongruenz_kernel::enveloppe as noyau;
use kongruenz_kernel::vocabulaire::{
    self as voc, ErreurTable, ErreurVocabulaire, TableVocabulaires, TypeParent,
};

use crate::{Charge, CodeRefus, TypeMessage, Vocabulaire};

/// Seule version de chaque type dans la tranche.
pub const VERSION_COURANTE: NonZeroU64 = NonZeroU64::MIN;

impl TypeMessage {
    /// Les dix types, dans l'ordre de la table du PRD.
    pub const TOUS: [Self; 10] = [
        Self::RfcProposer,
        Self::RfcProposee,
        Self::RfcConsentir,
        Self::RfcConsentementDonne,
        Self::RfcObjecter,
        Self::RfcObjectionLevee,
        Self::ConflitSignaler,
        Self::ConflitSignale,
        Self::ConflitDeciderEscalade,
        Self::ConflitEscaladeDecidee,
    ];

    /// Le vocabulaire du type : la table, écrite une seule fois.
    #[must_use]
    pub const fn vocabulaire(self) -> Vocabulaire {
        match self {
            Self::RfcProposer | Self::RfcConsentir | Self::RfcObjecter => {
                Vocabulaire::AdconCommande
            }
            Self::RfcProposee | Self::RfcConsentementDonne | Self::RfcObjectionLevee => {
                Vocabulaire::AdconEvenement
            }
            Self::ConflitSignaler => Vocabulaire::OpconCommande,
            Self::ConflitSignale => Vocabulaire::OpconEvenement,
            // Hypothèse I-3 : l'escalade est une décision administrative.
            Self::ConflitDeciderEscalade => Vocabulaire::AdconCommande,
            Self::ConflitEscaladeDecidee => Vocabulaire::AdconEvenement,
        }
    }

    /// Nom du type parent (A-7, `[à confirmer]`) : le parent de la chaîne et du genre du type.
    /// Relu par la table du noyau, qui refuse un parent inconnu ou d'une autre chaîne.
    #[must_use]
    pub const fn parent(self) -> &'static str {
        match self.vocabulaire() {
            Vocabulaire::AdconCommande => "kongruenz.adcon.Commande",
            Vocabulaire::AdconEvenement => "kongruenz.adcon.Evenement",
            Vocabulaire::OpconCommande => "kongruenz.opcon.Commande",
            Vocabulaire::OpconEvenement => "kongruenz.opcon.Evenement",
        }
    }

    /// `(agregat, nom)` du type, sous le module `associe`.
    #[must_use]
    pub const fn segments(self) -> (&'static str, &'static str) {
        match self {
            Self::RfcProposer => ("rfc", "Proposer"),
            Self::RfcConsentir => ("rfc", "Consentir"),
            Self::RfcObjecter => ("rfc", "Objecter"),
            Self::RfcProposee => ("rfc", "Proposee"),
            Self::RfcConsentementDonne => ("rfc", "ConsentementDonne"),
            Self::RfcObjectionLevee => ("rfc", "ObjectionLevee"),
            Self::ConflitSignaler => ("conflit", "Signaler"),
            Self::ConflitDeciderEscalade => ("conflit", "DeciderEscalade"),
            Self::ConflitSignale => ("conflit", "Signale"),
            Self::ConflitEscaladeDecidee => ("conflit", "EscaladeDecidee"),
        }
    }

    /// Le type du noyau, à la version donnée.
    ///
    /// # Errors
    /// Jamais pour les dix types (leurs segments sont dans la forme du noyau) ; l'erreur reste
    /// typée plutôt que de paniquer.
    pub fn vers_noyau(self, version: NonZeroU64) -> Result<noyau::TypeMessage, noyau::ErreurForme> {
        let (agregat, nom) = self.segments();
        Ok(noyau::TypeMessage::new(
            noyau::Segment::try_from("associe")?,
            noyau::Segment::try_from(agregat)?,
            noyau::NomType::try_from(nom)?,
            version,
        ))
    }

    /// Le type de transport d'un type du noyau, s'il est l'un des dix (toute version).
    #[must_use]
    pub fn depuis_noyau(t: &noyau::TypeMessage) -> Option<Self> {
        if t.module.as_str() != "associe" {
            return None;
        }
        Self::TOUS
            .into_iter()
            .find(|x| x.segments() == (t.agregat.as_str(), t.nom.as_str()))
    }
}

impl From<Vocabulaire> for noyau::Vocabulaire {
    fn from(v: Vocabulaire) -> Self {
        match v {
            Vocabulaire::AdconCommande => Self::AdconCommande,
            Vocabulaire::AdconEvenement => Self::AdconEvenement,
            Vocabulaire::OpconCommande => Self::OpconCommande,
            Vocabulaire::OpconEvenement => Self::OpconEvenement,
        }
    }
}

impl From<noyau::Vocabulaire> for Vocabulaire {
    fn from(v: noyau::Vocabulaire) -> Self {
        match v {
            noyau::Vocabulaire::AdconCommande => Self::AdconCommande,
            noyau::Vocabulaire::AdconEvenement => Self::AdconEvenement,
            noyau::Vocabulaire::OpconCommande => Self::OpconCommande,
            noyau::Vocabulaire::OpconEvenement => Self::OpconEvenement,
        }
    }
}

/// Erreur de construction de la table des dix types.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurTableTranche {
    #[error(transparent)]
    Table(#[from] ErreurTable),
    #[error(transparent)]
    Forme(#[from] noyau::ErreurForme),
}

/// La table du noyau pour les dix types de la tranche, en version courante.
///
/// # Errors
/// Si la table n'est pas une fonction type → vocabulaire (impossible par construction ; testé).
pub fn table_vocabulaires() -> Result<TableVocabulaires, ErreurTableTranche> {
    let entrees = TypeMessage::TOUS
        .into_iter()
        .map(|t| {
            Ok((
                t.vers_noyau(VERSION_COURANTE)?,
                t.vocabulaire().into(),
                TypeParent::try_from(t.parent())?,
            ))
        })
        .collect::<Result<Vec<_>, ErreurTableTranche>>()?;
    Ok(TableVocabulaires::avec_parents(entrees)?)
}

impl voc::Charge for Charge {
    fn convient_a(&self, type_message: &noyau::TypeMessage) -> bool {
        let Some(t) = TypeMessage::depuis_noyau(type_message) else {
            return false;
        };
        matches!(
            (self, t),
            (
                Self::Proposer(_),
                TypeMessage::RfcProposer | TypeMessage::RfcProposee
            ) | (
                Self::Consentir(_),
                TypeMessage::RfcConsentir | TypeMessage::RfcConsentementDonne
            ) | (
                Self::Objecter(_),
                TypeMessage::RfcObjecter | TypeMessage::RfcObjectionLevee
            ) | (
                Self::Signaler(_),
                TypeMessage::ConflitSignaler | TypeMessage::ConflitSignale
            ) | (
                Self::DeciderEscalade(_),
                TypeMessage::ConflitDeciderEscalade | TypeMessage::ConflitEscaladeDecidee
            )
        )
    }
}

impl From<ErreurVocabulaire> for CodeRefus {
    fn from(e: ErreurVocabulaire) -> Self {
        match e {
            // Le contrat n'a pas de code « version inconnue » : un type à une version inconnue
            // est un type inconnu `[à confirmer : code dédié au contrat ?]`.
            ErreurVocabulaire::TypeInconnu | ErreurVocabulaire::VersionInconnue => {
                Self::TypeInconnu
            }
            ErreurVocabulaire::VocabulaireIncompatible => Self::VocabulaireIncompatible,
            ErreurVocabulaire::ChargeIncompatible => Self::SchemaInvalide,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::enveloppe::{
        ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, TraceId,
    };
    use kongruenz_kernel::event_store::Version;
    use kongruenz_kernel::time::OccurredAt;
    use kongruenz_kernel::vocabulaire::Charge as _;

    fn enveloppe(t: TypeMessage, v: Vocabulaire) -> Enveloppe {
        Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(t.vers_noyau(VERSION_COURANTE).unwrap())
            .vocabulaire(v.into())
            .survenu_le(OccurredAt(chrono::Utc::now()))
            .agregat_id(uuid::Uuid::nil())
            .agregat_version(Version(1))
            .acteur(ActeurId::try_from("sujet-fictif").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
            .cause(MessageId::new())
            .construire()
            .unwrap()
    }

    fn charge(json: serde_json::Value) -> Charge {
        serde_json::from_value(json).unwrap()
    }

    fn charge_proposer() -> Charge {
        charge(serde_json::json!({
            "proposition_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708192",
            "sujet": { "espace": "doctrine", "identifiant": "doctrine-1" }
        }))
    }

    fn charge_consentir() -> Charge {
        charge(serde_json::json!({
            "proposition_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708192",
            "consentement": "consentir"
        }))
    }

    // @happy — les dix types de la tranche, chacun dans le vocabulaire de la table du PRD.
    #[test]
    fn les_dix_types_ont_chacun_leur_vocabulaire() {
        use TypeMessage as T;
        use Vocabulaire as V;
        let attendu = [
            (T::RfcProposer, V::AdconCommande),
            (T::RfcProposee, V::AdconEvenement),
            (T::RfcConsentir, V::AdconCommande),
            (T::RfcConsentementDonne, V::AdconEvenement),
            (T::RfcObjecter, V::AdconCommande),
            (T::RfcObjectionLevee, V::AdconEvenement),
            (T::ConflitSignaler, V::OpconCommande),
            (T::ConflitSignale, V::OpconEvenement),
            (T::ConflitDeciderEscalade, V::AdconCommande),
            (T::ConflitEscaladeDecidee, V::AdconEvenement),
        ];
        let table = table_vocabulaires().unwrap();
        assert_eq!(table.len(), 10);
        for (t, v) in attendu {
            assert_eq!(t.vocabulaire(), v, "{t:?}");
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(table.vocabulaire(&n), Ok(v.into()));
            // Le nom du noyau et le nom de transport disent la même chose.
            assert_eq!(
                serde_json::to_value(t).unwrap(),
                serde_json::json!(n.nom_qualifie())
            );
            assert_eq!(TypeMessage::depuis_noyau(&n), Some(t));
        }
    }

    // @negative — type inconnu, version inconnue : refusés, codés au contrat.
    #[test]
    fn type_et_version_inconnus_refuses() {
        let table = table_vocabulaires().unwrap();
        let inconnu = noyau::TypeMessage::new(
            noyau::Segment::try_from("associe").unwrap(),
            noyau::Segment::try_from("rfc").unwrap(),
            noyau::NomType::try_from("Supprimer").unwrap(),
            VERSION_COURANTE,
        );
        assert_eq!(
            table.vocabulaire(&inconnu),
            Err(ErreurVocabulaire::TypeInconnu)
        );
        let v2 = TypeMessage::RfcProposer
            .vers_noyau(NonZeroU64::new(2).unwrap())
            .unwrap();
        assert_eq!(
            table.vocabulaire(&v2),
            Err(ErreurVocabulaire::VersionInconnue)
        );
        assert_eq!(
            CodeRefus::from(ErreurVocabulaire::VersionInconnue),
            CodeRefus::TypeInconnu
        );
        assert!(
            serde_json::from_value::<TypeMessage>(serde_json::json!("associe.rfc.Supprimer"))
                .is_err()
        );
    }

    // @edge — `@context` schema.org présent ou absent : la commande est lue et vérifiée.
    #[test]
    fn contexte_schema_org_present_ou_absent() {
        let mut c = serde_json::json!({
            "message_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708193",
            "type": "associe.rfc.Consentir",
            "version": 1,
            "charge": serde_json::to_value(charge_consentir()).unwrap()
        });
        let table = table_vocabulaires().unwrap();
        for avec in [false, true] {
            if avec {
                c["@context"] = serde_json::json!("https://schema.org");
            }
            let cmd: crate::Commande = serde_json::from_value(c.clone()).unwrap();
            assert_eq!(cmd.contexte.is_some(), avec);
            let e = enveloppe(cmd.type_message, cmd.type_message.vocabulaire());
            assert_eq!(table.verifier_message(&e, &cmd.charge), Ok(()));
        }
    }

    // @security — un événement OPCON présenté comme ADCON est refusé (vocabulaire_incompatible).
    #[test]
    fn evenement_opcon_presente_comme_adcon_refuse() {
        let table = table_vocabulaires().unwrap();
        let e = enveloppe(TypeMessage::ConflitSignale, Vocabulaire::AdconEvenement);
        let signal = charge(serde_json::json!({
            "conflit_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708194",
            "objet": { "espace": "document", "identifiant": "doc-1" }
        }));
        let refus = table.verifier_message(&e, &signal).unwrap_err();
        assert_eq!(refus, ErreurVocabulaire::VocabulaireIncompatible);
        assert_eq!(CodeRefus::from(refus), CodeRefus::VocabulaireIncompatible);
    }

    // @security — une charge d'un type présentée sous un autre est refusée.
    #[test]
    fn charge_d_un_autre_type_refusee() {
        let table = table_vocabulaires().unwrap();
        let e = enveloppe(TypeMessage::RfcConsentir, Vocabulaire::AdconCommande);
        assert_eq!(
            table.verifier_message(&e, &charge_proposer()),
            Err(ErreurVocabulaire::ChargeIncompatible)
        );
        assert_eq!(table.verifier_message(&e, &charge_consentir()), Ok(()));
        // Chaque charge ne convient qu'aux deux types de son couple commande / événement.
        for c in [charge_proposer(), charge_consentir()] {
            let n = TypeMessage::TOUS
                .into_iter()
                .filter(|t| c.convient_a(&t.vers_noyau(VERSION_COURANTE).unwrap()))
                .count();
            assert_eq!(n, 2);
        }
    }

    // @happy — chacun des dix types a un parent fermé, de sa chaîne et de son genre (A-7).
    #[test]
    fn chaque_type_de_la_tranche_a_son_parent() {
        let tb = table_vocabulaires().unwrap();
        for t in TypeMessage::TOUS {
            let p = tb.parent(&t.vers_noyau(VERSION_COURANTE).unwrap()).unwrap();
            assert_eq!(p.nom(), t.parent(), "{t:?}");
            assert_eq!(Vocabulaire::from(p.vocabulaire()), t.vocabulaire(), "{t:?}");
        }
    }
}
