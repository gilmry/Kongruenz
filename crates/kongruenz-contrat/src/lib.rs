//! Types de transport du contrat de l'OS associé (ADR-013), et du déploiement consenti
//! (ADR-019 ; contrat v0.4.0 : lecture d'une demande et codes de refus du déploiement, story L.3b),
//! et de l'OS d'entité (ADR-022 ; contrat v0.5.0, story E0.2).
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

/// Les types de message du contrat : dix de l'associé, huit du déploiement (ADR-019),
/// vingt-deux de l'entité (ADR-022).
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
    #[serde(rename = "entite.entite.ProposerConstitution")]
    EntiteProposerConstitution,
    #[serde(rename = "entite.entite.ConsentirConstitution")]
    EntiteConsentirConstitution,
    #[serde(rename = "entite.entite.AdmettreMembre")]
    EntiteAdmettreMembre,
    #[serde(rename = "entite.entite.RetirerMembre")]
    EntiteRetirerMembre,
    #[serde(rename = "entite.entite.OuvrirMandat")]
    EntiteOuvrirMandat,
    #[serde(rename = "entite.entite.CloreMandat")]
    EntiteCloreMandat,
    #[serde(rename = "entite.entite.ReecrireForme")]
    EntiteReecrireForme,
    #[serde(rename = "entite.entite.DurcirPlafond")]
    EntiteDurcirPlafond,
    #[serde(rename = "entite.entite.ProposerDecision")]
    EntiteProposerDecision,
    #[serde(rename = "entite.entite.Voter")]
    EntiteVoter,
    #[serde(rename = "entite.entite.ConstaterResultat")]
    EntiteConstaterResultat,
    #[serde(rename = "entite.entite.ConstitutionProposee")]
    EntiteConstitutionProposee,
    #[serde(rename = "entite.entite.ConstitutionConsentie")]
    EntiteConstitutionConsentie,
    #[serde(rename = "entite.entite.MembreAdmis")]
    EntiteMembreAdmis,
    #[serde(rename = "entite.entite.MembreRetire")]
    EntiteMembreRetire,
    #[serde(rename = "entite.entite.MandatOuvert")]
    EntiteMandatOuvert,
    #[serde(rename = "entite.entite.MandatClos")]
    EntiteMandatClos,
    #[serde(rename = "entite.entite.FormeReecrite")]
    EntiteFormeReecrite,
    #[serde(rename = "entite.entite.PlafondDurci")]
    EntitePlafondDurci,
    #[serde(rename = "entite.entite.DecisionProposee")]
    EntiteDecisionProposee,
    #[serde(rename = "entite.entite.VoixExprimee")]
    EntiteVoixExprimee,
    #[serde(rename = "entite.entite.ResultatConstate")]
    EntiteResultatConstate,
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
    #[serde(rename = "entite.entite")]
    Entite,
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

texte_contraint!(
    /// Personne, par l'identifiant opaque qu'est le sujet d'un jeton (forme d'`ActeurId` du
    /// noyau) : `^[A-Za-z0-9._:-]{1,128}$` ; jamais un nom.
    Personne,
    |s| {
        !s.is_empty()
            && s.len() <= 128
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._:-".contains(&c))
    },
    "personne hors forme"
);

/// Niveau maximal d'habilitation qu'un maillon de la chaîne admet : 1 à 3 (ADR-012 § 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Plafond(u8);

impl TryFrom<u8> for Plafond {
    type Error = &'static str;
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        if (1..=3).contains(&n) {
            Ok(Self(n))
        } else {
            Err("plafond hors de 1 à 3")
        }
    }
}

impl From<Plafond> for u8 {
    fn from(p: Plafond) -> Self {
        p.0
    }
}

/// Taille maximale d'une liste d'une proposition de constitution : limite contre l'abus (CWE-770),
/// jamais une règle de droit.
pub const CONSTITUTION_MAX: usize = 16;

/// Taille maximale d'une liste d'une vue de l'entité.
pub const VUE_ENTITE_MAX: usize = 200;

/// Liste de `MIN` à `MAX` éléments ; au-delà, refusée à la lecture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<T>", into = "Vec<T>")]
pub struct Liste<T: Clone, const MIN: usize, const MAX: usize>(Vec<T>);

impl<T: Clone, const MIN: usize, const MAX: usize> TryFrom<Vec<T>> for Liste<T, MIN, MAX> {
    type Error = &'static str;
    fn try_from(v: Vec<T>) -> Result<Self, Self::Error> {
        if (MIN..=MAX).contains(&v.len()) {
            Ok(Self(v))
        } else {
            Err("liste hors bornes")
        }
    }
}

impl<T: Clone, const MIN: usize, const MAX: usize> From<Liste<T, MIN, MAX>> for Vec<T> {
    fn from(l: Liste<T, MIN, MAX>) -> Self {
        l.0
    }
}

/// Liste d'une vue de l'entité, au plus [`VUE_ENTITE_MAX`].
pub type ListeVue<T> = Liste<T, 0, VUE_ENTITE_MAX>;

/// Les fondateurs cités : de 1 à [`CONSTITUTION_MAX`] personnes, chacune une seule fois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Personne>", into = "Vec<Personne>")]
pub struct Fondateurs(Vec<Personne>);

impl TryFrom<Vec<Personne>> for Fondateurs {
    type Error = &'static str;
    fn try_from(v: Vec<Personne>) -> Result<Self, Self::Error> {
        if !(1..=CONSTITUTION_MAX).contains(&v.len()) {
            return Err("liste hors bornes");
        }
        if v.iter().enumerate().any(|(i, p)| v[..i].contains(p)) {
            return Err("fondateur cité deux fois");
        }
        Ok(Self(v))
    }
}

impl From<Fondateurs> for Vec<Personne> {
    fn from(f: Fondateurs) -> Self {
        f.0
    }
}

/// Pays d'une forme juridique, liste fermée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pays {
    Be,
}

/// Type d'une forme juridique, liste fermée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeForme {
    Asbl,
}

/// Forme juridique d'une entité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forme {
    pub pays: Pays,
    #[serde(rename = "type")]
    pub type_forme: TypeForme,
}

/// Les deux organes d'une entité, un de chaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeOrgane {
    AssembleeGenerale,
    OrganeAdministration,
}

/// Ce qui donne voix : une qualité de membre à l'assemblée générale, un mandat à l'organe
/// d'administration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeTitre {
    QualiteDeMembre,
    Mandat,
}

/// Le titre sous lequel un acte est fait.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Titre {
    #[serde(rename = "type")]
    pub type_titre: TypeTitre,
    pub id: IdUuid,
}

/// Ce sur quoi porte une décision, liste fermée reconnue par `type`. `Reference` n'a pas
/// d'enregistrement : la décision est son propre effet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ObjetDecision {
    AdmettreMembre {
        personne: Personne,
        qualite_id: IdUuid,
    },
    RetirerMembre {
        qualite_id: IdUuid,
    },
    OuvrirMandat {
        organe_id: IdUuid,
        personne: Personne,
        mandat_id: IdUuid,
    },
    CloreMandat {
        mandat_id: IdUuid,
    },
    ReecrireForme {
        forme: Forme,
    },
    DurcirPlafond {
        organe_id: IdUuid,
        plafond: Plafond,
    },
    Reference {
        reference: Reference,
    },
}

/// Les identifiants des deux organes, choisis à la proposition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrganesProposes {
    pub assemblee_generale: IdUuid,
    pub organe_administration: IdUuid,
}

/// Un administrateur désigné à la constitution, et l'identifiant du mandat qui s'ouvrira.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdministrateurInitial {
    pub personne: Personne,
    pub mandat_id: IdUuid,
}

/// Charge de `entite.entite.ProposerConstitution` : la structure complète de
/// l'entité à constituer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeProposerConstitution {
    pub entite_id: IdUuid,
    pub forme: Forme,
    pub plafond: Plafond,
    pub fondateurs: Fondateurs,
    pub organes: OrganesProposes,
    pub organe_designe: TypeOrgane,
    /// Une qualité par fondateur, dans l'ordre de `fondateurs`.
    pub qualites: Liste<IdUuid, 1, CONSTITUTION_MAX>,
    pub administrateurs_initiaux: Liste<AdministrateurInitial, 0, CONSTITUTION_MAX>,
}

/// Valeur unique du consentement à la constitution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsentementConstitution {
    ConsentirConstitution,
}

/// Charge de `entite.entite.ConsentirConstitution` : le consentement d'un
/// fondateur cité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConsentirConstitution {
    pub entite_id: IdUuid,
    pub consentement: ConsentementConstitution,
}

/// Charge de `entite.entite.AdmettreMembre` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeAdmettreMembre {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub personne: Personne,
    pub qualite_id: IdUuid,
}

/// Charge de `entite.entite.RetirerMembre` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeRetirerMembre {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub qualite_id: IdUuid,
}

/// Charge de `entite.entite.OuvrirMandat` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeOuvrirMandat {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub organe_id: IdUuid,
    pub personne: Personne,
    pub mandat_id: IdUuid,
}

/// Charge de `entite.entite.CloreMandat` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeCloreMandat {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub mandat_id: IdUuid,
}

/// Charge de `entite.entite.ReecrireForme` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeReecrireForme {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub forme: Forme,
}

/// Charge de `entite.entite.DurcirPlafond` : l'enregistrement d'une
/// décision adoptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeDurcirPlafond {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub organe_id: IdUuid,
    pub plafond: Plafond,
}

/// Charge de `entite.entite.ProposerDecision` : une proposition soumise à un
/// organe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeProposerDecision {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub organe_id: IdUuid,
    pub titre: Titre,
    pub objet: ObjetDecision,
    /// La décision antérieure que celle-ci corrige.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub corrige: Option<IdUuid>,
}

/// Valeur d'une voix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValeurVoix {
    Pour,
    Contre,
    Abstention,
}

/// Charge de `entite.entite.Voter` : une voix, sous le titre qui la porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeVoter {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub voix: ValeurVoix,
}

/// Résultat constaté par une personne ; jamais calculé des voix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultatDecision {
    Adoptee,
    Rejetee,
    SansSuite,
}

/// Charge de `entite.entite.ConstaterResultat` : le résultat constaté, qui clôt la
/// décision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConstaterResultat {
    pub entite_id: IdUuid,
    pub decision_id: IdUuid,
    pub titre: Titre,
    pub resultat: ResultatDecision,
}

/// Une charge parmi vingt, reconnue par sa forme (formes exclusives deux à deux, comme le `oneOf`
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
    ProposerConstitution(ChargeProposerConstitution),
    ConsentirConstitution(ChargeConsentirConstitution),
    AdmettreMembre(ChargeAdmettreMembre),
    RetirerMembre(ChargeRetirerMembre),
    OuvrirMandat(ChargeOuvrirMandat),
    CloreMandat(ChargeCloreMandat),
    ReecrireForme(ChargeReecrireForme),
    DurcirPlafond(ChargeDurcirPlafond),
    ProposerDecision(ChargeProposerDecision),
    Voter(ChargeVoter),
    ConstaterResultat(ChargeConstaterResultat),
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

/// Situation d'une entité ; une entité inconnue rend 404, jamais une situation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SituationEntite {
    EnConstitution,
    Constituee,
}

/// Une version de la forme juridique, numérotée à partir de 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionDeForme {
    pub version: NonZeroU64,
    pub pays: Pays,
    #[serde(rename = "type")]
    pub type_forme: TypeForme,
}

/// La forme courante et les précédentes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormeEntite {
    pub courante: VersionDeForme,
    /// Les versions anciennes seulement, jamais la courante.
    pub versions: ListeVue<VersionDeForme>,
}

/// Un organe d'une entité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrganeEntite {
    pub organe_id: IdUuid,
    #[serde(rename = "type")]
    pub type_organe: TypeOrgane,
    /// Le plafond effectif : celui de l'organe s'il est durci, sinon celui de l'entité.
    pub plafond: Plafond,
    /// Vrai pour l'organe désigné à la constitution.
    pub designe: bool,
}

/// Un fondateur cité, et s'il a consenti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FondateurEntite {
    pub personne: Personne,
    pub consenti: bool,
}

/// Une qualité de membre, ouverte tant que `close_le` est absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualiteDeMembre {
    pub qualite_id: IdUuid,
    pub personne: Personne,
    pub ouverte_le: Horodatage,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub close_le: Option<Horodatage>,
}

/// Un mandat dans un organe, ouvert tant que `clos_le` est absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mandat {
    pub mandat_id: IdUuid,
    pub organe_id: IdUuid,
    pub personne: Personne,
    pub ouvert_le: Horodatage,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub clos_le: Option<Horodatage>,
}

/// État d'une décision d'organe ; aucune ne se clôt par le temps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatDecision {
    Proposee,
    Close,
}

/// Une décision, en bref, dans la vue de l'entité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionEntite {
    pub decision_id: IdUuid,
    pub organe_id: IdUuid,
    pub etat: EtatDecision,
}

/// Vue d'une entité (`GET /v1/entites/{entite_id}`, contrat v0.5.0) : ni acteur d'enveloppe, ni
/// identifiant de jeton, ni charge brute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entite {
    pub entite_id: IdUuid,
    pub situation: SituationEntite,
    pub version: NonZeroU64,
    pub forme: FormeEntite,
    pub plafond: Plafond,
    pub organes: ListeVue<OrganeEntite>,
    pub fondateurs: ListeVue<FondateurEntite>,
    pub qualites: ListeVue<QualiteDeMembre>,
    pub mandats: ListeVue<Mandat>,
    pub decisions: ListeVue<DecisionEntite>,
    /// L'état de la chaîne de la seule entité, à l'instant de la lecture.
    pub chaine: EtatChaine,
}

/// Une voix exprimée, et la version du fait qui la porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoixDecision {
    pub titre: Titre,
    pub valeur: ValeurVoix,
    pub version: NonZeroU64,
}

/// Le résultat constaté, et la version du fait qui le porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstatDecision {
    pub resultat: ResultatDecision,
    pub titre: Titre,
    pub version: NonZeroU64,
}

/// Vue d'une décision d'organe (`GET /v1/entites/{entite_id}/decisions/{decision_id}`, contrat
/// v0.5.0) : qui a voté ou constaté se lit par le titre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionOrgane {
    pub decision_id: IdUuid,
    pub organe_id: IdUuid,
    pub objet: ObjetDecision,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub corrige: Option<IdUuid>,
    pub etat: EtatDecision,
    pub voix: ListeVue<VoixDecision>,
    /// Présent dès que la décision est close.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub constat: Option<ConstatDecision>,
    /// La version de l'enregistrement qui a exécuté la décision.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub executee_a: Option<NonZeroU64>,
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
    /// L'acteur ne tient pas de titre ouvert qui lui donne voix pour cet acte (entité, v0.5.0).
    SansTitre,
    /// Une seconde voix, différente, sur la même décision (entité, v0.5.0).
    VoixDejaExprimee,
    /// La décision citée n'est pas adoptée, ou est déjà exécutée (entité, v0.5.0).
    DecisionNonAdoptee,
    /// Le plafond demandé est plus lâche que celui de l'entité, ou sous le niveau requis (entité,
    /// v0.5.0).
    PlafondAffaibli,
    /// La qualité ou le mandat est déjà ouvert pour cette personne (entité, v0.5.0).
    TitreDejaOuvert,
    /// Un mandat demandé dans un organe qui n'en porte pas (entité, v0.5.0).
    OrganeInadmis,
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
