//! Types de transport du contrat de l'OS associé (ADR-013), et du déploiement consenti
//! (ADR-019 ; contrat v0.4.0 : lecture d'une demande et codes de refus du déploiement, story L.3b).
//!
//! Source : `docs/contrat/openapi.yaml`, d'où sont tirés les schémas
//! `docs/contrat/schemas/<Type>.1.json`. Ici, le contrat est tenu **par la
//! forme** : chaque objet refuse les champs inconnus, chaque énumération est
//! fermée, aucun champ n'accepte de texte libre. Le gate `contrat` vérifie que
//! ces types et les schémas disent la même chose sur chaque exemple et
//! contre-exemple. Les valeurs contraintes gardent leur texte d'origine, pour
//! que la relecture rende exactement ce qui a été reçu.

use std::num::NonZeroU64;

pub mod vocabulaires;

use serde::{Deserialize, Deserializer, Serialize};

/// Un champ facultatif présent doit porter une valeur : `null` est refusé,
/// comme dans le schéma.
fn present<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(d).map(Some)
}

fn hexa_minuscule(s: &str, longueur: usize) -> bool {
    s.len() == longueur
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

macro_rules! texte_contraint {
    ($(#[$doc:meta])* $nom:ident, $controle:expr, $message:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $nom(String);

        impl TryFrom<String> for $nom {
            type Error = &'static str;
            fn try_from(s: String) -> Result<Self, Self::Error> {
                let controle: fn(&str) -> bool = $controle;
                if controle(&s) { Ok(Self(s)) } else { Err($message) }
            }
        }

        impl From<$nom> for String {
            fn from(v: $nom) -> Self {
                v.0
            }
        }

        impl $nom {
            /// Le texte reçu, déjà contrôlé.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

texte_contraint!(
    /// UUID sous sa forme à tirets (format `uuid` du schéma).
    IdUuid,
    |s| {
        let b = s.as_bytes();
        s.len() == 36
            && [8, 13, 18, 23].iter().all(|&i| b[i] == b'-')
            && b.iter().enumerate().all(|(i, c)| [8, 13, 18, 23].contains(&i) || c.is_ascii_hexdigit())
    },
    "uuid mal formé"
);

texte_contraint!(
    /// Identifiant court, jamais une phrase : `^[a-z0-9][a-z0-9._-]{0,63}$`.
    Identifiant,
    |s| {
        let b = s.as_bytes();
        !b.is_empty()
            && b.len() <= 64
            && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
            && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(c))
    },
    "identifiant hors forme"
);

texte_contraint!(
    /// Empreinte SHA-256 en hexadécimal minuscule.
    Empreinte,
    |s| hexa_minuscule(s, 64),
    "empreinte hors forme"
);

texte_contraint!(
    /// Identifiant de trace W3C (32 hexadécimaux minuscules).
    TraceId,
    |s| hexa_minuscule(s, 32),
    "trace hors forme"
);

texte_contraint!(
    /// Révision Git : un commit complet, 40 hexadécimaux minuscules ; jamais une branche ni un
    /// préfixe (ADR-019).
    Revision,
    |s| hexa_minuscule(s, 40),
    "révision hors forme"
);

texte_contraint!(
    /// Date RFC 3339 avec `T` (format `date-time` du schéma).
    Horodatage,
    |s| s.as_bytes().get(10) == Some(&b'T') && chrono::DateTime::parse_from_rfc3339(s).is_ok(),
    "date hors forme"
);

/// Les types de message du contrat : dix de l'associé, huit du déploiement (ADR-019).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeMessage {
    #[serde(rename = "associe.rfc.Proposer")]
    RfcProposer,
    #[serde(rename = "associe.rfc.Consentir")]
    RfcConsentir,
    #[serde(rename = "associe.rfc.Objecter")]
    RfcObjecter,
    #[serde(rename = "associe.rfc.Proposee")]
    RfcProposee,
    #[serde(rename = "associe.rfc.ConsentementDonne")]
    RfcConsentementDonne,
    #[serde(rename = "associe.rfc.ObjectionLevee")]
    RfcObjectionLevee,
    #[serde(rename = "associe.conflit.Signaler")]
    ConflitSignaler,
    #[serde(rename = "associe.conflit.DeciderEscalade")]
    ConflitDeciderEscalade,
    #[serde(rename = "associe.conflit.Signale")]
    ConflitSignale,
    #[serde(rename = "associe.conflit.EscaladeDecidee")]
    ConflitEscaladeDecidee,
    #[serde(rename = "deploiement.demande.Demander")]
    DeploiementDemander,
    #[serde(rename = "deploiement.demande.Autoriser")]
    DeploiementAutoriser,
    #[serde(rename = "deploiement.demande.ConstaterApplication")]
    DeploiementConstaterApplication,
    #[serde(rename = "deploiement.demande.ConstaterEchec")]
    DeploiementConstaterEchec,
    #[serde(rename = "deploiement.demande.Demandee")]
    DeploiementDemandee,
    #[serde(rename = "deploiement.demande.Autorisee")]
    DeploiementAutorisee,
    #[serde(rename = "deploiement.demande.Appliquee")]
    DeploiementAppliquee,
    #[serde(rename = "deploiement.demande.Echouee")]
    DeploiementEchouee,
}

/// Type de flux audité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluxType {
    #[serde(rename = "associe.rfc")]
    Rfc,
    #[serde(rename = "associe.conflit")]
    Conflit,
    #[serde(rename = "deploiement.demande")]
    DeploiementDemande,
}

/// Les quatre vocabulaires fermés (ADCON : contrôle administratif, OPCON : contrôle opératif).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vocabulaire {
    #[serde(rename = "adcon.commande")]
    AdconCommande,
    #[serde(rename = "adcon.evenement")]
    AdconEvenement,
    #[serde(rename = "opcon.commande")]
    OpconCommande,
    #[serde(rename = "opcon.evenement")]
    OpconEvenement,
}

/// Contexte schema.org, seule valeur admise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Contexte {
    #[serde(rename = "https://schema.org")]
    SchemaOrg,
}

/// Espace d'une référence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Espace {
    Doctrine,
    Rfc,
    Conflit,
    Document,
}

/// Référence à un objet, par identifiant et empreinte, jamais par texte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub espace: Espace,
    pub identifiant: Identifiant,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub empreinte: Option<Empreinte>,
}

/// Charge de `associe.rfc.Proposer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeProposer {
    pub proposition_id: IdUuid,
    pub sujet: Reference,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub conflit_escalade: Option<IdUuid>,
}

/// Valeur unique du consentement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Consentement {
    Consentir,
}

/// Charge de `associe.rfc.Consentir`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConsentir {
    pub proposition_id: IdUuid,
    pub consentement: Consentement,
}

/// Motif d'objection, fermé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motif {
    Alterite,
    Reversibilite,
    Doctrine,
}

/// Charge de `associe.rfc.Objecter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeObjecter {
    pub proposition_id: IdUuid,
    pub motif: Motif,
    pub reference: Reference,
}

/// Charge de `associe.conflit.Signaler`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeSignaler {
    pub conflit_id: IdUuid,
    pub objet: Reference,
}

/// Valeur unique de la décision d'escalade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Escalader,
}

/// Charge de `associe.conflit.DeciderEscalade`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeDeciderEscalade {
    pub conflit_id: IdUuid,
    pub decision: Decision,
}

/// Application déployable, liste fermée (ADR-019), décidée par le PO le 2026-12-12
/// (attente-l1, L1-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Application {
    /// Le binaire de l'OS d'associé.
    KongruenzTranche,
    /// Taginy, premier déploiement d'essai.
    Taginy,
    /// Carnet, second déploiement d'essai.
    Carnet,
}

/// Environnement visé (ADR-015, décision A10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Environnement {
    Dev,
    Staging,
    Production,
}

/// Substrat visé : exactement ceux d'ADR-018 (`deploiement/plomberie/substrats/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Substrat {
    PosteK3d,
    VpsK3d,
    VpsK3s,
    GrappeK3s,
    ZonesEclatees,
    Federation,
}

/// Motif d'échec rendu par l'exécutant, fermé : jamais un message libre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotifEchec {
    RevisionIntrouvable,
    ReconciliationEchouee,
    PointIrreversible,
    SubstratDifferent,
    ChaineRompue,
    DepotNonConforme,
}

/// Charge de `deploiement.demande.Demander` : la cible complète.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeDemander {
    pub demande_id: IdUuid,
    pub application: Application,
    pub revision: Revision,
    pub environnement: Environnement,
    pub substrat: Substrat,
}

/// Valeur unique de l'autorisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autorisation {
    Autoriser,
}

/// Charge de `deploiement.demande.Autoriser` : le consentement nomme la cible (ADR-019).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeAutoriser {
    pub demande_id: IdUuid,
    pub application: Application,
    pub revision: Revision,
    pub environnement: Environnement,
    pub substrat: Substrat,
    pub autorisation: Autorisation,
}

/// Charge de `deploiement.demande.ConstaterApplication`, rendue par l'exécutant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConstaterApplication {
    pub demande_id: IdUuid,
    pub revision: Revision,
    pub substrat: Substrat,
}

/// Charge de `deploiement.demande.ConstaterEchec`, rendue par l'exécutant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConstaterEchec {
    pub demande_id: IdUuid,
    pub substrat: Substrat,
    pub motif: MotifEchec,
}

/// Une charge parmi neuf, reconnue par sa forme (formes exclusives deux à deux, comme le `oneOf`
/// du schéma).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Charge {
    Proposer(ChargeProposer),
    Consentir(ChargeConsentir),
    Objecter(ChargeObjecter),
    Signaler(ChargeSignaler),
    DeciderEscalade(ChargeDeciderEscalade),
    Demander(ChargeDemander),
    Autoriser(ChargeAutoriser),
    ConstaterApplication(ChargeConstaterApplication),
    ConstaterEchec(ChargeConstaterEchec),
}

/// Commande reçue sur le bus de commandes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commande {
    pub message_id: IdUuid,
    #[serde(rename = "type")]
    pub type_message: TypeMessage,
    pub version: NonZeroU64,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub trace_id: Option<TraceId>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub cause: Option<IdUuid>,
    #[serde(
        rename = "@context",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub contexte: Option<Contexte>,
    pub charge: Charge,
}

/// Accusé de réception d'une commande.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accuse {
    pub message_id: IdUuid,
    pub fait_id: IdUuid,
    pub flux_type: FluxType,
    pub flux_id: IdUuid,
    pub version: NonZeroU64,
    pub hash_entree: Empreinte,
    pub doublon: bool,
}

/// Rôle porté par un fait, jamais une personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Associe,
}

/// État de l'objet après le fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    Ouverte,
    Consentie,
    Objectee,
    ConflitEnAttenteDeDecision,
    ConflitEscalade,
}

/// Ligne de projection : ni nom, ni identifiant de jeton, ni charge brute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fait {
    pub sequence: i64,
    #[serde(rename = "type")]
    pub type_message: TypeMessage,
    pub vocabulaire: Vocabulaire,
    pub survenu_le: Horodatage,
    pub flux_type: FluxType,
    pub flux_id: IdUuid,
    pub version: NonZeroU64,
    pub role: Role,
    pub etat: Etat,
}

/// Résultat d'une vérification de chaîne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultatChaine {
    Intacte,
    Rompue,
}

/// État de la chaîne joint à une page de faits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EtatChaine {
    pub derniere_verification: Horodatage,
    pub resultat: ResultatChaine,
}

/// Taille maximale d'une page de faits.
pub const FAITS_PAR_PAGE: usize = 200;

/// Faits d'une page, au plus [`FAITS_PAR_PAGE`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Fait>", into = "Vec<Fait>")]
pub struct Faits(Vec<Fait>);

impl TryFrom<Vec<Fait>> for Faits {
    type Error = &'static str;
    fn try_from(v: Vec<Fait>) -> Result<Self, Self::Error> {
        if v.len() <= FAITS_PAR_PAGE {
            Ok(Self(v))
        } else {
            Err("page trop longue")
        }
    }
}

impl From<Faits> for Vec<Fait> {
    fn from(f: Faits) -> Self {
        f.0
    }
}

/// Une page de faits, pour la vue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageFaits {
    pub faits: Faits,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub suivant: Option<i64>,
    pub chaine: EtatChaine,
}

/// État d'une demande de déploiement, celui de son dernier fait (contrat v0.4.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatDeploiement {
    Demandee,
    Autorisee,
    Appliquee,
    Echouee,
}

/// La cible d'un déploiement, telle qu'un fait signé la porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CibleDeploiement {
    pub application: Application,
    pub revision: Revision,
    pub environnement: Environnement,
    pub substrat: Substrat,
}

/// Le fait `Autorisee` d'une demande : la cible de sa propre charge, sa version et son hachage
/// d'entrée (ADR-019 § 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutorisationDeploiement {
    pub cible: CibleDeploiement,
    pub version: NonZeroU64,
    pub hash_entree: Empreinte,
}

/// Vue d'une demande de déploiement (`GET /v1/deploiements/{demande_id}`, contrat v0.4.0) : ni
/// acteur, ni identifiant de jeton, ni charge brute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deploiement {
    pub demande_id: IdUuid,
    pub etat: EtatDeploiement,
    pub version: NonZeroU64,
    /// La cible demandée, lue dans le fait `Demandee`.
    pub cible: CibleDeploiement,
    /// Présente dès que la demande est autorisée.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub autorisation: Option<AutorisationDeploiement>,
    /// L'état de la chaîne de la seule demande, à l'instant de la lecture.
    pub chaine: EtatChaine,
}

/// Raison d'une rupture de chaîne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RaisonRupture {
    Charge,
    Precedent,
    Entree,
    Signature,
    TrouDeVersion,
    CleInconnue,
}

impl From<kongruenz_kernel::audit::RaisonRupture> for RaisonRupture {
    fn from(r: kongruenz_kernel::audit::RaisonRupture) -> Self {
        use kongruenz_kernel::audit::RaisonRupture as N;
        match r {
            N::Charge => Self::Charge,
            N::Precedent => Self::Precedent,
            N::Entree => Self::Entree,
            N::Signature => Self::Signature,
            N::TrouDeVersion => Self::TrouDeVersion,
            N::CleInconnue => Self::CleInconnue,
        }
    }
}

/// Première rupture trouvée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rupture {
    pub version: NonZeroU64,
    pub raison: RaisonRupture,
}

/// Verdict de vérification d'un flux audité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub flux_type: FluxType,
    pub flux_id: IdUuid,
    pub resultat: ResultatChaine,
    pub entrees: u64,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub dernier_hash: Option<Empreinte>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rupture: Option<Rupture>,
}

/// Codes de refus, fermés : un refus ne porte jamais de message libre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeRefus {
    JetonAbsent,
    JetonInvalide,
    JetonExpire,
    JetonRevoque,
    HorsPortee,
    NiveauInsuffisant,
    ActeurNonHumain,
    SchemaInvalide,
    TypeInconnu,
    VocabulaireIncompatible,
    ObjetInconnu,
    ObjetClos,
    ConflitNonEscalade,
    ConflitDeVersion,
    SignataireIndisponible,
    FluxInconnu,
    /// L'acte n'est pas admis de cette nature d'acteur (déploiement, v0.4.0).
    NatureNonAdmise,
    /// Un constat avant l'autorisation (déploiement, v0.4.0).
    NonAutorisee,
    /// La cible consentie ou constatée n'est pas celle de la demande (déploiement, v0.4.0).
    CibleDifferente,
    /// La personne qui a demandé n'autorise pas elle-même (déploiement, v0.4.0).
    MemeDemandeur,
}

impl CodeRefus {
    /// Code de refus d'une habilitation refusée ; `None` pour une panne du registre, qui n'est
    /// pas un refus (erreur technique, sans code au contrat).
    #[must_use]
    pub const fn depuis_habilitation(
        e: kongruenz_kernel::habilitation::ErreurHabilitation,
    ) -> Option<Self> {
        use kongruenz_kernel::habilitation::ErreurHabilitation as H;
        match e {
            H::Absente => Some(Self::JetonAbsent),
            H::Expiree => Some(Self::JetonExpire),
            H::HorsPortee => Some(Self::HorsPortee),
            H::NiveauInsuffisant => Some(Self::NiveauInsuffisant),
            H::ActeurNonHumain => Some(Self::ActeurNonHumain),
            H::Discordante => Some(Self::JetonInvalide),
            H::Revoquee => Some(Self::JetonRevoque),
            H::Indisponible => None,
        }
    }

    /// Code de refus d'un jeton refusé à la frontière ; `None` si la vérification est
    /// indisponible (erreur technique).
    #[must_use]
    pub const fn depuis_jeton(e: kongruenz_kernel::habilitation::ErreurJeton) -> Option<Self> {
        use kongruenz_kernel::habilitation::ErreurJeton as J;
        match e {
            J::Invalide => Some(Self::JetonInvalide),
            J::Expire => Some(Self::JetonExpire),
            J::Revoque => Some(Self::JetonRevoque),
            J::Indisponible => None,
        }
    }

    /// Code de refus d'un échec d'audit ; `None` pour une panne technique ou une incohérence
    /// interne, qui n'est pas un refus. Deux écritures concurrentes sur la même version perdent
    /// soit au scellement (le flux a déjà avancé : `VersionInattendue`), soit au magasin
    /// (`ConflitDeVersion`) selon l'ordre d'arrivée : le contrat n'en voit qu'un code.
    #[must_use]
    pub const fn depuis_auditer(e: &kongruenz_kernel::faits::ErreurAuditer) -> Option<Self> {
        use kongruenz_kernel::audit::{ErreurAudit as A, ErreurSignataire as S};
        use kongruenz_kernel::faits::{ErreurAuditer as E, ErreurMagasin as M};
        match e {
            E::Audit(A::VersionInattendue { .. }) | E::Magasin(M::ConflitDeVersion { .. }) => {
                Some(Self::ConflitDeVersion)
            }
            E::Audit(A::Signataire(S::Indisponible)) => Some(Self::SignataireIndisponible),
            E::Audit(A::FluxDifferent | A::Serialisation | A::Signataire(_))
            | E::Magasin(M::DejaTraite | M::Indisponible | M::Illisible) => None,
        }
    }
}

/// Réponse de refus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refus {
    pub code: CodeRefus,
}

#[cfg(test)]
mod tests_auditer {
    use super::CodeRefus;
    use kongruenz_kernel::audit::{ErreurAudit as A, ErreurSignataire as S};
    use kongruenz_kernel::event_store::Version;
    use kongruenz_kernel::faits::{ErreurAuditer as E, ErreurMagasin as M};

    // @edge — la course perdue au scellement ou au magasin donne le même code ; la panne du
    // signataire a le sien ; le reste n'est pas un refus.
    #[test]
    fn echecs_d_audit_au_contrat() {
        let v = |n| Version(n);
        let cas = [
            (
                E::Audit(A::VersionInattendue {
                    attendue: v(3),
                    recue: v(2),
                }),
                Some(CodeRefus::ConflitDeVersion),
            ),
            (
                E::Magasin(M::ConflitDeVersion {
                    attendue: v(3),
                    recue: v(2),
                }),
                Some(CodeRefus::ConflitDeVersion),
            ),
            (
                E::Audit(A::Signataire(S::Indisponible)),
                Some(CodeRefus::SignataireIndisponible),
            ),
            (E::Audit(A::Signataire(S::Refuse)), None),
            (E::Magasin(M::Indisponible), None),
            (E::Magasin(M::DejaTraite), None),
        ];
        for (e, attendu) in cas {
            assert_eq!(CodeRefus::depuis_auditer(&e), attendu, "{e:?}");
        }
    }

    // @negative — chaque refus de jeton a son code ; l'indisponibilité n'en a pas.
    #[test]
    fn refus_de_jeton_au_contrat() {
        use kongruenz_kernel::habilitation::ErreurJeton as J;
        let cas = [
            (J::Invalide, Some(CodeRefus::JetonInvalide)),
            (J::Expire, Some(CodeRefus::JetonExpire)),
            (J::Revoque, Some(CodeRefus::JetonRevoque)),
            (J::Indisponible, None),
        ];
        for (e, attendu) in cas {
            assert_eq!(CodeRefus::depuis_jeton(e), attendu, "{e:?}");
        }
    }
}

#[cfg(test)]
mod tests_habilitation {
    use super::CodeRefus;
    use kongruenz_kernel::habilitation::ErreurHabilitation as H;

    // @negative — chaque refus d'habilitation a son code au contrat ; la panne n'en a pas.
    #[test]
    fn refus_d_habilitation_au_contrat() {
        let cas = [
            (H::Absente, Some("jeton_absent")),
            (H::Expiree, Some("jeton_expire")),
            (H::HorsPortee, Some("hors_portee")),
            (H::NiveauInsuffisant, Some("niveau_insuffisant")),
            (H::ActeurNonHumain, Some("acteur_non_humain")),
            (H::Discordante, Some("jeton_invalide")),
            (H::Revoquee, Some("jeton_revoque")),
            (H::Indisponible, None),
        ];
        for (e, code) in cas {
            assert_eq!(
                CodeRefus::depuis_habilitation(e).map(|c| serde_json::to_value(c).unwrap()),
                code.map(serde_json::Value::from)
            );
        }
    }
}

#[cfg(test)]
mod tests_rupture {
    use super::RaisonRupture;
    use kongruenz_kernel::audit::RaisonRupture as N;

    // @happy — chaque raison du noyau prend le nom que le contrat énumère.
    #[test]
    fn raisons_du_noyau_au_contrat() {
        let cas = [
            (N::Charge, "charge"),
            (N::Precedent, "precedent"),
            (N::Entree, "entree"),
            (N::Signature, "signature"),
            (N::TrouDeVersion, "trou_de_version"),
            (N::CleInconnue, "cle_inconnue"),
        ];
        for (noyau, nom) in cas {
            assert_eq!(
                serde_json::to_value(RaisonRupture::from(noyau)).unwrap(),
                serde_json::Value::from(nom)
            );
        }
    }
}
