//! Les types du contrat et leur vocabulaire (FR-005, story 1.2) : **le** point où la table
//! type → vocabulaire est écrite, et les conversions vers le noyau, par `match` exhaustifs.
//!
//! Dix types de l'associé ; huit du déploiement consenti (story L.1, ADR-019), tous en OPCON ;
//! vingt-deux de l'OS d'entité (story E0.2, ADR-022), tous en ADCON.
//!
//! Placement : ce crate possède les types de transport ; la table vit avec eux en attendant
//! `associe-domain` (épopée 2), qui la reprendra. Le noyau ne dépend jamais de ce crate. Chaque
//! module a sa table : celle de l'associé ([`table_vocabulaires`]) ignore le déploiement, que
//! l'OS d'associé refuse donc comme type inconnu tant qu'aucun cas d'usage ne le traite (L.2). De
//! même pour l'entité ([`table_vocabulaires_entite`]).
//!
//! Le bus d'un type n'est pas un champ : c'est le genre de son vocabulaire
//! ([`noyau::Vocabulaire::est_commande`]) ; une commande descend par le bus de commandes, un fait
//! remonte par le bus d'événements.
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

/// Seule version de chaque type dans la tranche (déploiement compris).
pub const VERSION_COURANTE: NonZeroU64 = NonZeroU64::MIN;

impl TypeMessage {
    /// Les dix types de l'associé, dans l'ordre de la table du PRD.
    pub const ASSOCIE: [Self; 10] = [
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

    /// Les huit types du déploiement consenti (ADR-019), chaque commande suivie de son fait.
    pub const DEPLOIEMENT: [Self; 8] = [
        Self::DeploiementDemander,
        Self::DeploiementDemandee,
        Self::DeploiementAutoriser,
        Self::DeploiementAutorisee,
        Self::DeploiementConstaterApplication,
        Self::DeploiementAppliquee,
        Self::DeploiementConstaterEchec,
        Self::DeploiementEchouee,
    ];

    /// Les vingt-deux types de l'OS d'entité (ADR-022), chaque commande suivie de son fait.
    pub const ENTITE: [Self; 22] = [
        Self::EntiteProposerConstitution,
        Self::EntiteConstitutionProposee,
        Self::EntiteConsentirConstitution,
        Self::EntiteConstitutionConsentie,
        Self::EntiteAdmettreMembre,
        Self::EntiteMembreAdmis,
        Self::EntiteRetirerMembre,
        Self::EntiteMembreRetire,
        Self::EntiteOuvrirMandat,
        Self::EntiteMandatOuvert,
        Self::EntiteCloreMandat,
        Self::EntiteMandatClos,
        Self::EntiteReecrireForme,
        Self::EntiteFormeReecrite,
        Self::EntiteDurcirPlafond,
        Self::EntitePlafondDurci,
        Self::EntiteProposerDecision,
        Self::EntiteDecisionProposee,
        Self::EntiteVoter,
        Self::EntiteVoixExprimee,
        Self::EntiteConstaterResultat,
        Self::EntiteResultatConstate,
    ];

    /// Tous les types du contrat.
    pub const TOUS: [Self; 40] = [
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
        Self::DeploiementDemander,
        Self::DeploiementDemandee,
        Self::DeploiementAutoriser,
        Self::DeploiementAutorisee,
        Self::DeploiementConstaterApplication,
        Self::DeploiementAppliquee,
        Self::DeploiementConstaterEchec,
        Self::DeploiementEchouee,
        Self::EntiteProposerConstitution,
        Self::EntiteConstitutionProposee,
        Self::EntiteConsentirConstitution,
        Self::EntiteConstitutionConsentie,
        Self::EntiteAdmettreMembre,
        Self::EntiteMembreAdmis,
        Self::EntiteRetirerMembre,
        Self::EntiteMembreRetire,
        Self::EntiteOuvrirMandat,
        Self::EntiteMandatOuvert,
        Self::EntiteCloreMandat,
        Self::EntiteMandatClos,
        Self::EntiteReecrireForme,
        Self::EntiteFormeReecrite,
        Self::EntiteDurcirPlafond,
        Self::EntitePlafondDurci,
        Self::EntiteProposerDecision,
        Self::EntiteDecisionProposee,
        Self::EntiteVoter,
        Self::EntiteVoixExprimee,
        Self::EntiteConstaterResultat,
        Self::EntiteResultatConstate,
    ];

    /// Le vocabulaire du type : la table, écrite une seule fois.
    #[must_use]
    #[expect(
        clippy::match_same_arms,
        reason = "une ligne par module : la table se lit module par module, et les mutants \
                  M-FR-005-2 et M-ADR-019-5 visent chacun sa ligne"
    )]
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
            // ADR-019 § 1 : déployer est un acte de la chaîne OPCON.
            Self::DeploiementDemander
            | Self::DeploiementAutoriser
            | Self::DeploiementConstaterApplication
            | Self::DeploiementConstaterEchec => Vocabulaire::OpconCommande,
            Self::DeploiementDemandee
            | Self::DeploiementAutorisee
            | Self::DeploiementAppliquee
            | Self::DeploiementEchouee => Vocabulaire::OpconEvenement,
            // ADR-022 : l'entité, ses organes et ses mandats relèvent du contrôle administratif.
            Self::EntiteProposerConstitution
            | Self::EntiteConsentirConstitution
            | Self::EntiteAdmettreMembre
            | Self::EntiteRetirerMembre
            | Self::EntiteOuvrirMandat
            | Self::EntiteCloreMandat
            | Self::EntiteReecrireForme
            | Self::EntiteDurcirPlafond
            | Self::EntiteProposerDecision
            | Self::EntiteVoter
            | Self::EntiteConstaterResultat => Vocabulaire::AdconCommande,
            Self::EntiteConstitutionProposee
            | Self::EntiteConstitutionConsentie
            | Self::EntiteMembreAdmis
            | Self::EntiteMembreRetire
            | Self::EntiteMandatOuvert
            | Self::EntiteMandatClos
            | Self::EntiteFormeReecrite
            | Self::EntitePlafondDurci
            | Self::EntiteDecisionProposee
            | Self::EntiteVoixExprimee
            | Self::EntiteResultatConstate => Vocabulaire::AdconEvenement,
        }
    }

    /// Le module qui possède le type.
    #[must_use]
    pub const fn module(self) -> &'static str {
        match self {
            Self::RfcProposer
            | Self::RfcConsentir
            | Self::RfcObjecter
            | Self::RfcProposee
            | Self::RfcConsentementDonne
            | Self::RfcObjectionLevee
            | Self::ConflitSignaler
            | Self::ConflitDeciderEscalade
            | Self::ConflitSignale
            | Self::ConflitEscaladeDecidee => "associe",
            Self::DeploiementDemander
            | Self::DeploiementAutoriser
            | Self::DeploiementConstaterApplication
            | Self::DeploiementConstaterEchec
            | Self::DeploiementDemandee
            | Self::DeploiementAutorisee
            | Self::DeploiementAppliquee
            | Self::DeploiementEchouee => "deploiement",
            Self::EntiteProposerConstitution
            | Self::EntiteConsentirConstitution
            | Self::EntiteAdmettreMembre
            | Self::EntiteRetirerMembre
            | Self::EntiteOuvrirMandat
            | Self::EntiteCloreMandat
            | Self::EntiteReecrireForme
            | Self::EntiteDurcirPlafond
            | Self::EntiteProposerDecision
            | Self::EntiteVoter
            | Self::EntiteConstaterResultat
            | Self::EntiteConstitutionProposee
            | Self::EntiteConstitutionConsentie
            | Self::EntiteMembreAdmis
            | Self::EntiteMembreRetire
            | Self::EntiteMandatOuvert
            | Self::EntiteMandatClos
            | Self::EntiteFormeReecrite
            | Self::EntitePlafondDurci
            | Self::EntiteDecisionProposee
            | Self::EntiteVoixExprimee
            | Self::EntiteResultatConstate => "entite",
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

    /// `(agregat, nom)` du type, sous son [`module`](Self::module).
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
            Self::DeploiementDemander => ("demande", "Demander"),
            Self::DeploiementAutoriser => ("demande", "Autoriser"),
            Self::DeploiementConstaterApplication => ("demande", "ConstaterApplication"),
            Self::DeploiementConstaterEchec => ("demande", "ConstaterEchec"),
            Self::DeploiementDemandee => ("demande", "Demandee"),
            Self::DeploiementAutorisee => ("demande", "Autorisee"),
            Self::DeploiementAppliquee => ("demande", "Appliquee"),
            Self::DeploiementEchouee => ("demande", "Echouee"),
            Self::EntiteProposerConstitution => ("entite", "ProposerConstitution"),
            Self::EntiteConsentirConstitution => ("entite", "ConsentirConstitution"),
            Self::EntiteAdmettreMembre => ("entite", "AdmettreMembre"),
            Self::EntiteRetirerMembre => ("entite", "RetirerMembre"),
            Self::EntiteOuvrirMandat => ("entite", "OuvrirMandat"),
            Self::EntiteCloreMandat => ("entite", "CloreMandat"),
            Self::EntiteReecrireForme => ("entite", "ReecrireForme"),
            Self::EntiteDurcirPlafond => ("entite", "DurcirPlafond"),
            Self::EntiteProposerDecision => ("entite", "ProposerDecision"),
            Self::EntiteVoter => ("entite", "Voter"),
            Self::EntiteConstaterResultat => ("entite", "ConstaterResultat"),
            Self::EntiteConstitutionProposee => ("entite", "ConstitutionProposee"),
            Self::EntiteConstitutionConsentie => ("entite", "ConstitutionConsentie"),
            Self::EntiteMembreAdmis => ("entite", "MembreAdmis"),
            Self::EntiteMembreRetire => ("entite", "MembreRetire"),
            Self::EntiteMandatOuvert => ("entite", "MandatOuvert"),
            Self::EntiteMandatClos => ("entite", "MandatClos"),
            Self::EntiteFormeReecrite => ("entite", "FormeReecrite"),
            Self::EntitePlafondDurci => ("entite", "PlafondDurci"),
            Self::EntiteDecisionProposee => ("entite", "DecisionProposee"),
            Self::EntiteVoixExprimee => ("entite", "VoixExprimee"),
            Self::EntiteResultatConstate => ("entite", "ResultatConstate"),
        }
    }

    /// Le type du noyau, à la version donnée.
    ///
    /// # Errors
    /// Jamais pour les types du contrat (leurs segments sont dans la forme du noyau) ; l'erreur
    /// reste typée plutôt que de paniquer.
    pub fn vers_noyau(self, version: NonZeroU64) -> Result<noyau::TypeMessage, noyau::ErreurForme> {
        let (agregat, nom) = self.segments();
        Ok(noyau::TypeMessage::new(
            noyau::Segment::try_from(self.module())?,
            noyau::Segment::try_from(agregat)?,
            noyau::NomType::try_from(nom)?,
            version,
        ))
    }

    /// Le type de transport d'un type du noyau, s'il est l'un de ceux du contrat (toute version).
    #[must_use]
    pub fn depuis_noyau(t: &noyau::TypeMessage) -> Option<Self> {
        Self::TOUS.into_iter().find(|x| {
            x.module() == t.module.as_str() && x.segments() == (t.agregat.as_str(), t.nom.as_str())
        })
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

/// Erreur de construction d'une table de types.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurTableTranche {
    #[error(transparent)]
    Table(#[from] ErreurTable),
    #[error(transparent)]
    Forme(#[from] noyau::ErreurForme),
}

/// La table du noyau pour les dix types de l'associé, en version courante.
///
/// # Errors
/// Si la table n'est pas une fonction type → vocabulaire (impossible par construction ; testé).
pub fn table_vocabulaires() -> Result<TableVocabulaires, ErreurTableTranche> {
    table_de(&TypeMessage::ASSOCIE)
}

/// La table du noyau pour les huit types du déploiement consenti, en version courante.
///
/// # Errors
/// Si la table n'est pas une fonction type → vocabulaire (impossible par construction ; testé).
pub fn table_vocabulaires_deploiement() -> Result<TableVocabulaires, ErreurTableTranche> {
    table_de(&TypeMessage::DEPLOIEMENT)
}

/// La table du noyau pour les vingt-deux types de l'OS d'entité, en version courante.
///
/// # Errors
/// Si la table n'est pas une fonction type → vocabulaire (impossible par construction ; testé).
pub fn table_vocabulaires_entite() -> Result<TableVocabulaires, ErreurTableTranche> {
    table_de(&TypeMessage::ENTITE)
}

fn table_de(types: &[TypeMessage]) -> Result<TableVocabulaires, ErreurTableTranche> {
    let entrees = types
        .iter()
        .copied()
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
            ) | (
                Self::Demander(_),
                TypeMessage::DeploiementDemander | TypeMessage::DeploiementDemandee
            ) | (
                Self::Autoriser(_),
                TypeMessage::DeploiementAutoriser | TypeMessage::DeploiementAutorisee
            ) | (
                Self::ConstaterApplication(_),
                TypeMessage::DeploiementConstaterApplication | TypeMessage::DeploiementAppliquee
            ) | (
                Self::ConstaterEchec(_),
                TypeMessage::DeploiementConstaterEchec | TypeMessage::DeploiementEchouee
            ) | (
                Self::ProposerConstitution(_),
                TypeMessage::EntiteProposerConstitution | TypeMessage::EntiteConstitutionProposee
            ) | (
                Self::ConsentirConstitution(_),
                TypeMessage::EntiteConsentirConstitution | TypeMessage::EntiteConstitutionConsentie
            ) | (
                Self::AdmettreMembre(_),
                TypeMessage::EntiteAdmettreMembre | TypeMessage::EntiteMembreAdmis
            ) | (
                Self::RetirerMembre(_),
                TypeMessage::EntiteRetirerMembre | TypeMessage::EntiteMembreRetire
            ) | (
                Self::OuvrirMandat(_),
                TypeMessage::EntiteOuvrirMandat | TypeMessage::EntiteMandatOuvert
            ) | (
                Self::CloreMandat(_),
                TypeMessage::EntiteCloreMandat | TypeMessage::EntiteMandatClos
            ) | (
                Self::ReecrireForme(_),
                TypeMessage::EntiteReecrireForme | TypeMessage::EntiteFormeReecrite
            ) | (
                Self::DurcirPlafond(_),
                TypeMessage::EntiteDurcirPlafond | TypeMessage::EntitePlafondDurci
            ) | (
                Self::ProposerDecision(_),
                TypeMessage::EntiteProposerDecision | TypeMessage::EntiteDecisionProposee
            ) | (
                Self::Voter(_),
                TypeMessage::EntiteVoter | TypeMessage::EntiteVoixExprimee
            ) | (
                Self::ConstaterResultat(_),
                TypeMessage::EntiteConstaterResultat | TypeMessage::EntiteResultatConstate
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
        for t in TypeMessage::ASSOCIE {
            let p = tb.parent(&t.vers_noyau(VERSION_COURANTE).unwrap()).unwrap();
            assert_eq!(p.nom(), t.parent(), "{t:?}");
            assert_eq!(Vocabulaire::from(p.vocabulaire()), t.vocabulaire(), "{t:?}");
        }
    }

    fn charge_demander() -> Charge {
        charge(serde_json::json!({
            "demande_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708195",
            "application": "kongruenz-tranche",
            "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "environnement": "staging",
            "substrat": "vps-k3d"
        }))
    }

    fn charge_autoriser() -> Charge {
        charge(serde_json::json!({
            "demande_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708195",
            "application": "kongruenz-tranche",
            "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "environnement": "staging",
            "substrat": "vps-k3d",
            "autorisation": "autoriser"
        }))
    }

    // @happy — les huit types du déploiement (ADR-019) : chaîne OPCON, version 1, bus donné par
    // le genre, parent OPCON du même genre, nom qualifié sous le module `deploiement`.
    #[test]
    fn les_huit_types_du_deploiement_sont_opcon() {
        use TypeMessage as T;
        let attendu = [
            (T::DeploiementDemander, "deploiement.demande.Demander", true),
            (
                T::DeploiementDemandee,
                "deploiement.demande.Demandee",
                false,
            ),
            (
                T::DeploiementAutoriser,
                "deploiement.demande.Autoriser",
                true,
            ),
            (
                T::DeploiementAutorisee,
                "deploiement.demande.Autorisee",
                false,
            ),
            (
                T::DeploiementConstaterApplication,
                "deploiement.demande.ConstaterApplication",
                true,
            ),
            (
                T::DeploiementAppliquee,
                "deploiement.demande.Appliquee",
                false,
            ),
            (
                T::DeploiementConstaterEchec,
                "deploiement.demande.ConstaterEchec",
                true,
            ),
            (T::DeploiementEchouee, "deploiement.demande.Echouee", false),
        ];
        assert_eq!(attendu.map(|(t, _, _)| t), TypeMessage::DEPLOIEMENT);
        let table = table_vocabulaires_deploiement().unwrap();
        assert_eq!(table.len(), 8);
        for (t, nom, commande) in attendu {
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(n.nom_qualifie(), nom);
            assert_eq!(n.version, VERSION_COURANTE);
            assert_eq!(serde_json::to_value(t).unwrap(), serde_json::json!(nom));
            assert_eq!(TypeMessage::depuis_noyau(&n), Some(t));
            let v = if commande {
                Vocabulaire::OpconCommande
            } else {
                Vocabulaire::OpconEvenement
            };
            assert_eq!(t.vocabulaire(), v, "{t:?}");
            assert_eq!(table.vocabulaire(&n), Ok(v.into()));
            assert_eq!(noyau::Vocabulaire::from(v).est_commande(), commande);
            let p = table.parent(&n).unwrap();
            assert_eq!(p.nom(), t.parent());
            assert_eq!(
                p.nom(),
                if commande {
                    "kongruenz.opcon.Commande"
                } else {
                    "kongruenz.opcon.Evenement"
                }
            );
        }
    }

    // @negative — chaque module a sa table : l'associé ne connaît pas le déploiement, ni
    // l'inverse ; un type d'un module ne se relit pas sous un autre module.
    #[test]
    fn tables_de_l_associe_et_du_deploiement_disjointes() {
        let associe = table_vocabulaires().unwrap();
        let deploiement = table_vocabulaires_deploiement().unwrap();
        for t in TypeMessage::DEPLOIEMENT {
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(associe.vocabulaire(&n), Err(ErreurVocabulaire::TypeInconnu));
        }
        for t in TypeMessage::ASSOCIE {
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(
                deploiement.vocabulaire(&n),
                Err(ErreurVocabulaire::TypeInconnu)
            );
        }
        let deguise = noyau::TypeMessage::new(
            noyau::Segment::try_from("associe").unwrap(),
            noyau::Segment::try_from("demande").unwrap(),
            noyau::NomType::try_from("Autoriser").unwrap(),
            VERSION_COURANTE,
        );
        assert_eq!(TypeMessage::depuis_noyau(&deguise), None);
        assert_eq!(TypeMessage::TOUS.len(), 40);
    }

    // @security — un fait de déploiement présenté comme ADCON est refusé ; la charge d'une
    // demande ne passe pas pour un consentement, ni l'inverse.
    #[test]
    fn deploiement_vocabulaire_et_charge_tenus() {
        let table = table_vocabulaires_deploiement().unwrap();
        let e = enveloppe(
            TypeMessage::DeploiementAutorisee,
            Vocabulaire::AdconEvenement,
        );
        assert_eq!(
            table.verifier_message(&e, &charge_autoriser()),
            Err(ErreurVocabulaire::VocabulaireIncompatible)
        );
        let e = enveloppe(
            TypeMessage::DeploiementAutoriser,
            Vocabulaire::OpconCommande,
        );
        assert_eq!(table.verifier_message(&e, &charge_autoriser()), Ok(()));
        assert_eq!(
            table.verifier_message(&e, &charge_demander()),
            Err(ErreurVocabulaire::ChargeIncompatible)
        );
        // Chaque charge ne convient qu'aux deux types de son couple commande / fait.
        for c in [charge_demander(), charge_autoriser()] {
            let n = TypeMessage::TOUS
                .into_iter()
                .filter(|t| c.convient_a(&t.vers_noyau(VERSION_COURANTE).unwrap()))
                .count();
            assert_eq!(n, 2);
        }
    }

    // @edge — les formes des charges sont exclusives : une demande se relit en demande, un
    // consentement en consentement (le `oneOf` du schéma et l'`untagged` de serde d'accord).
    #[test]
    fn charges_du_deploiement_reconnues_par_leur_forme() {
        assert!(matches!(charge_demander(), Charge::Demander(_)));
        assert!(matches!(charge_autoriser(), Charge::Autoriser(_)));
        let app = charge(serde_json::json!({
            "demande_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708195",
            "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "substrat": "poste-k3d"
        }));
        assert!(matches!(app, Charge::ConstaterApplication(_)));
        let ech = charge(serde_json::json!({
            "demande_id": "0193b6f2-7c1e-7d2a-9b3c-4d5e6f708195",
            "substrat": "poste-k3d",
            "motif": "substrat_different"
        }));
        assert!(matches!(ech, Charge::ConstaterEchec(_)));
    }

    // @happy et @negative — les vingt-deux types de l'entité (ADR-022) : chaîne ADCON, version 1,
    // chaque commande suivie de son fait, parent ADCON du même genre, nom de transport égal au nom
    // du noyau ; la table de l'entité ne partage aucun type avec celles des deux autres modules.
    #[test]
    fn table_vocabulaires_entite_adcon_et_disjointe() {
        let table = table_vocabulaires_entite().unwrap();
        assert_eq!(table.len(), 22);
        for (i, t) in TypeMessage::ENTITE.into_iter().enumerate() {
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(
                serde_json::to_value(t).unwrap(),
                serde_json::json!(n.nom_qualifie())
            );
            assert!(n.nom_qualifie().starts_with("entite.entite."), "{t:?}");
            assert_eq!(TypeMessage::depuis_noyau(&n), Some(t));
            let (v, parent) = if i % 2 == 0 {
                (Vocabulaire::AdconCommande, "kongruenz.adcon.Commande")
            } else {
                (Vocabulaire::AdconEvenement, "kongruenz.adcon.Evenement")
            };
            assert_eq!(table.vocabulaire(&n), Ok(v.into()), "{t:?}");
            assert_eq!(table.parent(&n).unwrap().nom(), parent, "{t:?}");
            for autre in [
                table_vocabulaires().unwrap(),
                table_vocabulaires_deploiement().unwrap(),
            ] {
                assert_eq!(autre.vocabulaire(&n), Err(ErreurVocabulaire::TypeInconnu));
            }
        }
        for t in TypeMessage::ASSOCIE
            .into_iter()
            .chain(TypeMessage::DEPLOIEMENT)
        {
            let n = t.vers_noyau(VERSION_COURANTE).unwrap();
            assert_eq!(table.vocabulaire(&n), Err(ErreurVocabulaire::TypeInconnu));
        }
    }
}
