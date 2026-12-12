//! Audit chaîné et signé au noyau (ADR-011 ; FR-003, story 1.3).
//!
//! Une [`EntreeAudit`] est **scellée** par [`sceller`] : hachage de la charge, `hash_entree`
//! d'ADR-011 ([`calculer_hash_entree`]), signature obligatoire des 32 octets de `hash_entree`
//! par le port [`Signataire`]. Une écriture sans signature échoue : aucune entrée partielle.
//!
//! La vérification d'une signature ne dépend pas du signataire : le [`Trousseau`] tient les clés
//! publiques Ed25519 par identifiant de clé, et la même routine vérifie une signature locale
//! (développement) ou une signature d'OpenBao transit (cluster).
//!
//! Une `EntreeAudit` n'est pas digne de confiance par elle-même (ses champs sont publics : un
//! adaptateur la relit de sa base). Seul le chemin de vérification du noyau la rend digne de
//! foi.

use std::collections::BTreeMap;

use async_trait::async_trait;
use ed25519_dalek::{Signature, VerifyingKey};
use thiserror::Error;

use crate::enveloppe::{Enveloppe, ErreurForme, opaque, texte_contraint};
use crate::event_store::{ChampsCouverts, Hash32, StreamId, Version, calculer_hash_entree, sha256};
use crate::vocabulaire::Charge;

texte_contraint!(
    /// Identifiant d'une clé de signature (`local-…`, `transit:<nom>:v<n>`…), jamais la clé.
    CleId,
    opaque,
    ErreurForme::Opaque
);

/// Signature d'une entrée : 64 octets Ed25519 et l'identifiant de la clé qui les a produits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureEntree {
    pub cle_id: CleId,
    pub octets: Vec<u8>,
}

/// Échec du signataire. Ne porte jamais de matériau de clé ni de réponse brute du service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurSignataire {
    #[error("signataire indisponible")]
    Indisponible,
    #[error("le signataire a refusé de signer")]
    Refuse,
    #[error("réponse du signataire hors forme")]
    ReponseHorsForme,
}

/// Port de signature (ADR-011) : local en développement, OpenBao transit dans le cluster.
#[async_trait]
pub trait Signataire: Send + Sync {
    /// Signe les 32 octets de `hash_entree`.
    async fn signer(&self, hash_entree: &Hash32) -> Result<SignatureEntree, ErreurSignataire>;

    /// La clé qui signe aujourd'hui.
    fn cle_courante(&self) -> CleId;
}

/// Refus d'une signature à la vérification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurVerification {
    #[error("clé inconnue du trousseau")]
    CleInconnue,
    #[error("signature invalide")]
    SignatureInvalide,
}

/// Clé publique refusée par le trousseau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurCle {
    #[error("clé publique hors forme")]
    HorsForme,
    #[error("identifiant de clé déjà pris par une autre clé")]
    Conflit,
}

/// Clés publiques connues, par identifiant. Une clé retirée de la rotation y reste : elle
/// vérifie encore, elle ne signe plus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trousseau {
    cles: BTreeMap<CleId, VerifyingKey>,
}

impl Trousseau {
    /// Un trousseau vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute une clé publique Ed25519 (32 octets).
    ///
    /// # Errors
    /// Clé hors forme, ou identifiant déjà pris par une autre clé.
    pub fn ajouter(&mut self, id: CleId, publique: &[u8]) -> Result<(), ErreurCle> {
        let octets: [u8; 32] = publique.try_into().map_err(|_| ErreurCle::HorsForme)?;
        let cle = VerifyingKey::from_bytes(&octets).map_err(|_| ErreurCle::HorsForme)?;
        match self.cles.get(&id) {
            Some(existante) if *existante != cle => Err(ErreurCle::Conflit),
            _ => {
                self.cles.insert(id, cle);
                Ok(())
            }
        }
    }

    /// Vérifie la signature d'un `hash_entree` (vérification stricte, sans malléabilité).
    ///
    /// # Errors
    /// [`ErreurVerification::CleInconnue`] ou [`ErreurVerification::SignatureInvalide`].
    pub fn verifier(
        &self,
        hash_entree: &Hash32,
        signature: &SignatureEntree,
    ) -> Result<(), ErreurVerification> {
        let cle = self
            .cles
            .get(&signature.cle_id)
            .ok_or(ErreurVerification::CleInconnue)?;
        let sig = Signature::from_slice(&signature.octets)
            .map_err(|_| ErreurVerification::SignatureInvalide)?;
        cle.verify_strict(&hash_entree.0, &sig)
            .map_err(|_| ErreurVerification::SignatureInvalide)
    }

    /// Nombre de clés connues.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cles.len()
    }

    /// Vrai si aucune clé n'est connue.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cles.is_empty()
    }

    /// Les clés publiques connues (identifiant, 32 octets), dans l'ordre des identifiants.
    pub fn cles(&self) -> impl Iterator<Item = (&CleId, [u8; 32])> {
        self.cles.iter().map(|(id, cle)| (id, cle.to_bytes()))
    }
}

/// Une entrée du journal d'audit d'un flux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeAudit {
    pub enveloppe: Enveloppe,
    /// Octets canoniques de la charge fermée (JSON, champs dans l'ordre de déclaration).
    pub charge: Vec<u8>,
    pub hash_charge: Hash32,
    pub hash_precedent: Hash32,
    pub hash_entree: Hash32,
    pub signature: SignatureEntree,
}

impl EntreeAudit {
    /// Le flux de l'entrée : type d'agrégat (`module.agregat`) et identifiant.
    #[must_use]
    pub fn flux(&self) -> StreamId {
        flux_de(&self.enveloppe)
    }

    /// La version de l'agrégat après ce fait.
    #[must_use]
    pub const fn version(&self) -> Version {
        self.enveloppe.agregat_version()
    }

    /// Recalcule `hash_entree` à partir des champs tels qu'ils sont.
    #[must_use]
    pub fn recalculer_hash_entree(&self) -> Hash32 {
        hash_entree_de(&self.enveloppe, &self.hash_precedent, &self.hash_charge)
    }
}

/// Le flux d'une enveloppe.
#[must_use]
pub fn flux_de(e: &Enveloppe) -> StreamId {
    StreamId::new(e.type_message().agregat_type(), e.agregat_id())
}

fn hash_entree_de(e: &Enveloppe, hash_precedent: &Hash32, hash_charge: &Hash32) -> Hash32 {
    let agregat_type = e.type_message().agregat_type();
    calculer_hash_entree(&ChampsCouverts {
        hash_precedent,
        hash_charge,
        agregat_type: &agregat_type,
        agregat_id: e.agregat_id(),
        version: e.agregat_version(),
        survenu_le: e.survenu_le(),
        type_message: e.type_message(),
        acteur: e.acteur(),
        nature_acteur: e.nature_acteur(),
        role: e.role(),
        cause: e.cause(),
    })
}

/// Refus de sceller une entrée.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurAudit {
    #[error("version inattendue : {} attendue, {} reçue", attendue.0, recue.0)]
    VersionInattendue { attendue: Version, recue: Version },
    #[error("l'entrée précédente appartient à un autre flux")]
    FluxDifferent,
    #[error("charge non sérialisable")]
    Serialisation,
    #[error(transparent)]
    Signataire(#[from] ErreurSignataire),
}

/// Octets canoniques d'une charge fermée.
///
/// # Errors
/// [`ErreurAudit::Serialisation`] si la charge ne se sérialise pas.
pub fn octets_charge<C: Charge>(charge: &C) -> Result<Vec<u8>, ErreurAudit> {
    serde_json::to_vec(charge).map_err(|_| ErreurAudit::Serialisation)
}

/// Scelle le fait suivant d'un flux : chaîne sur `precedent` (genèse s'il n'y en a pas), hache,
/// signe. Si le signataire échoue, aucune entrée n'est produite.
///
/// # Errors
/// Version qui ne suit pas, précédent d'un autre flux, charge non sérialisable, signataire en
/// échec.
pub async fn sceller<C: Charge>(
    precedent: Option<&EntreeAudit>,
    enveloppe: Enveloppe,
    charge: &C,
    signataire: &dyn Signataire,
) -> Result<EntreeAudit, ErreurAudit> {
    let (hash_precedent, attendue) = match precedent {
        None => (Hash32::GENESIS, Version::INITIAL.next()),
        Some(p) => {
            if p.flux() != flux_de(&enveloppe) {
                return Err(ErreurAudit::FluxDifferent);
            }
            (p.hash_entree, p.version().next())
        }
    };
    if enveloppe.agregat_version() != attendue {
        return Err(ErreurAudit::VersionInattendue {
            attendue,
            recue: enveloppe.agregat_version(),
        });
    }
    let octets = octets_charge(charge)?;
    let hash_charge = sha256(&octets);
    let hash_entree = hash_entree_de(&enveloppe, &hash_precedent, &hash_charge);
    let signature = signataire.signer(&hash_entree).await?;
    Ok(EntreeAudit {
        enveloppe,
        charge: octets,
        hash_charge,
        hash_precedent,
        hash_entree,
        signature,
    })
}

/// Raison d'une rupture de chaîne (contrat : `Verification.rupture.raison`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RaisonRupture {
    /// La charge ne redonne pas son `hash_charge`.
    Charge,
    /// `hash_precedent` ne désigne pas l'entrée précédente (genèse pour la première).
    Precedent,
    /// Un champ couvert ne redonne pas `hash_entree`.
    Entree,
    /// La signature ne vérifie pas `hash_entree` sous la clé nommée.
    Signature,
    /// La version attendue manque (suppression, insertion, désordre).
    TrouDeVersion,
    /// La clé nommée n'est pas au trousseau.
    CleInconnue,
}

/// Résultat du rejeu d'une chaîne (FR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Chaque entrée est cohérente, chaînée et signée par une clé connue.
    Intacte {
        entrees: u64,
        dernier_hash: Option<Hash32>,
    },
    /// Première entrée fautive : sa version (attendue) et la raison.
    Rompue {
        version: Version,
        raison: RaisonRupture,
    },
}

/// Rejoue la chaîne d'un flux, entrées dans l'ordre de lecture, et rend le premier défaut.
///
/// Limite : la suppression des **dernières** entrées laisse une chaîne plus courte mais intacte ;
/// elle ne se voit qu'avec une ancre extérieure (dernier hachage publié ou signé ailleurs).
#[must_use]
pub fn verifier_chaine(flux: &StreamId, entrees: &[EntreeAudit], trousseau: &Trousseau) -> Verdict {
    let mut precedent = Hash32::GENESIS;
    let mut attendue = Version::INITIAL;
    for e in entrees {
        attendue = attendue.next();
        let rompue = |raison| Verdict::Rompue {
            version: attendue,
            raison,
        };
        if e.version() != attendue {
            return rompue(RaisonRupture::TrouDeVersion);
        }
        if e.flux() != *flux {
            return rompue(RaisonRupture::Entree);
        }
        if e.hash_precedent != precedent {
            return rompue(RaisonRupture::Precedent);
        }
        if let Err(raison) = verifier_entree(e, trousseau) {
            return rompue(raison);
        }
        precedent = e.hash_entree;
    }
    Verdict::Intacte {
        entrees: attendue.0,
        dernier_hash: entrees.last().map(|e| e.hash_entree),
    }
}

/// Vérifie une entrée seule, hors de sa chaîne : charge, hachage d'entrée recalculé, signature.
///
/// # Errors
/// La première [`RaisonRupture`] constatée, dans cet ordre.
pub fn verifier_entree(e: &EntreeAudit, trousseau: &Trousseau) -> Result<(), RaisonRupture> {
    if sha256(&e.charge) != e.hash_charge {
        return Err(RaisonRupture::Charge);
    }
    if e.recalculer_hash_entree() != e.hash_entree {
        return Err(RaisonRupture::Entree);
    }
    match trousseau.verifier(&e.hash_entree, &e.signature) {
        Ok(()) => Ok(()),
        Err(ErreurVerification::CleInconnue) => Err(RaisonRupture::CleInconnue),
        Err(ErreurVerification::SignatureInvalide) => Err(RaisonRupture::Signature),
    }
}

#[cfg(test)]
pub(crate) mod essai {
    //! Outils de test : signataire Ed25519 à clé tirée de `/dev/urandom`, jamais une graine
    //! constante ; charge fictive ; enveloppes fictives.

    use std::io::Read;
    use std::num::NonZeroU64;
    use std::sync::Mutex;

    use chrono::{TimeZone, Utc};
    use ed25519_dalek::{Signer, SigningKey};
    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use super::*;
    use crate::enveloppe::{
        ActeurId, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId, TypeMessage,
        Vocabulaire,
    };
    use crate::time::OccurredAt;

    pub fn graine() -> [u8; 32] {
        let mut g = [0u8; 32];
        std::fs::File::open("/dev/urandom")
            .unwrap()
            .read_exact(&mut g)
            .unwrap();
        g
    }

    /// Signataire de test, avec rotation.
    pub struct SignataireEssai {
        cles: Mutex<(u32, SigningKey)>,
        pub en_panne: bool,
    }

    impl SignataireEssai {
        pub fn new() -> Self {
            Self {
                cles: Mutex::new((1, SigningKey::from_bytes(&graine()))),
                en_panne: false,
            }
        }
        pub fn en_panne() -> Self {
            Self {
                en_panne: true,
                ..Self::new()
            }
        }
        pub fn publique(&self) -> (CleId, [u8; 32]) {
            let g = self.cles.lock().unwrap();
            (
                CleId::try_from(format!("essai-{}", g.0)).unwrap(),
                g.1.verifying_key().to_bytes(),
            )
        }
        pub fn tourner(&self) {
            let mut g = self.cles.lock().unwrap();
            *g = (g.0 + 1, SigningKey::from_bytes(&graine()));
        }
        pub fn trousseau(&self) -> Trousseau {
            let mut t = Trousseau::new();
            let (id, p) = self.publique();
            t.ajouter(id, &p).unwrap();
            t
        }
    }

    #[async_trait]
    impl Signataire for SignataireEssai {
        async fn signer(&self, h: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
            if self.en_panne {
                return Err(ErreurSignataire::Indisponible);
            }
            let g = self.cles.lock().unwrap();
            Ok(SignatureEntree {
                cle_id: CleId::try_from(format!("essai-{}", g.0)).unwrap(),
                octets: g.1.sign(&h.0).to_bytes().to_vec(),
            })
        }
        fn cle_courante(&self) -> CleId {
            self.publique().0
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ChargeEssai {
        pub objet: Uuid,
        pub rang: u32,
    }

    impl Charge for ChargeEssai {
        fn convient_a(&self, _t: &TypeMessage) -> bool {
            true
        }
    }

    pub fn enveloppe(agregat: Uuid, version: u64, cause: u128) -> Enveloppe {
        Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(TypeMessage::new(
                Segment::try_from("associe").unwrap(),
                Segment::try_from("rfc").unwrap(),
                NomType::try_from("ConsentementDonne").unwrap(),
                NonZeroU64::MIN,
            ))
            .vocabulaire(Vocabulaire::AdconEvenement)
            .survenu_le(OccurredAt(
                Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap(),
            ))
            .agregat_id(agregat)
            .agregat_version(Version(version))
            .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
            .cause(MessageId(Uuid::from_u128(cause)))
            .construire()
            .unwrap()
    }

    /// Une chaîne de `n` entrées scellées par `s`.
    pub async fn chaine(s: &SignataireEssai, n: u64) -> Vec<EntreeAudit> {
        let agregat = Uuid::now_v7();
        let mut v: Vec<EntreeAudit> = Vec::new();
        for i in 1..=n {
            let e = sceller(
                v.last(),
                enveloppe(agregat, i, u128::from(i)),
                &ChargeEssai {
                    objet: agregat,
                    rang: u32::try_from(i).unwrap(),
                },
                s,
            )
            .await
            .unwrap();
            v.push(e);
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::essai::*;
    use super::*;
    use crate::enveloppe::{
        ActeurId, MessageId, NatureActeur, NomType, Role, Segment, TypeMessage,
    };
    use crate::event_store::date_canonique;
    use crate::time::OccurredAt;
    use proptest::prelude::*;
    use uuid::Uuid;

    // @happy — trois faits, trois entrées chaînées et signées.
    #[tokio::test]
    async fn trois_faits_trois_entrees_chainees_et_signees() {
        let s = SignataireEssai::new();
        let t = s.trousseau();
        let c = chaine(&s, 3).await;
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].hash_precedent, Hash32::GENESIS);
        for i in 0..3 {
            assert_eq!(c[i].version(), Version(i as u64 + 1));
            assert_eq!(c[i].hash_charge, sha256(&c[i].charge));
            assert_eq!(c[i].recalculer_hash_entree(), c[i].hash_entree);
            assert_eq!(t.verifier(&c[i].hash_entree, &c[i].signature), Ok(()));
            if i > 0 {
                assert_eq!(c[i].hash_precedent, c[i - 1].hash_entree);
            }
        }
    }

    // @negative — un signataire en échec : aucune entrée.
    #[tokio::test]
    async fn signataire_en_echec_aucune_entree() {
        let bon = SignataireEssai::new();
        let mut c = chaine(&bon, 2).await;
        let panne = SignataireEssai::en_panne();
        let suivante = enveloppe(c[0].enveloppe.agregat_id(), 3, 3);
        let r = sceller(
            c.last(),
            suivante,
            &ChargeEssai {
                objet: Uuid::nil(),
                rang: 3,
            },
            &panne,
        )
        .await;
        assert_eq!(
            r,
            Err(ErreurAudit::Signataire(ErreurSignataire::Indisponible))
        );
        if let Ok(e) = r {
            c.push(e);
        }
        assert_eq!(c.len(), 2, "aucune entrée partielle");
    }

    // @negative — version qui ne suit pas, flux différent.
    #[tokio::test]
    async fn version_qui_ne_suit_pas_refusee() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 1).await;
        let charge = ChargeEssai {
            objet: Uuid::nil(),
            rang: 0,
        };
        let r = sceller(
            c.last(),
            enveloppe(c[0].enveloppe.agregat_id(), 3, 9),
            &charge,
            &s,
        )
        .await;
        assert_eq!(
            r,
            Err(ErreurAudit::VersionInattendue {
                attendue: Version(2),
                recue: Version(3)
            })
        );
        let r = sceller(c.last(), enveloppe(Uuid::now_v7(), 2, 9), &charge, &s).await;
        assert_eq!(r, Err(ErreurAudit::FluxDifferent));
        let r = sceller(None, enveloppe(Uuid::now_v7(), 2, 9), &charge, &s).await;
        assert!(matches!(r, Err(ErreurAudit::VersionInattendue { .. })));
    }

    // @edge — rotation : l'ancienne clé vérifie encore, elle ne signe plus.
    #[tokio::test]
    async fn rotation_l_ancienne_cle_verifie_et_ne_signe_plus() {
        let s = SignataireEssai::new();
        let mut t = s.trousseau();
        let ancienne = s.cle_courante();
        let c = chaine(&s, 1).await;
        s.tourner();
        let (id, p) = s.publique();
        t.ajouter(id.clone(), &p).unwrap();
        assert_ne!(id, ancienne);
        let e2 = sceller(
            c.last(),
            enveloppe(c[0].enveloppe.agregat_id(), 2, 2),
            &ChargeEssai {
                objet: Uuid::nil(),
                rang: 2,
            },
            &s,
        )
        .await
        .unwrap();
        assert_eq!(e2.signature.cle_id, id, "la nouvelle clé signe");
        assert_eq!(t.verifier(&c[0].hash_entree, &c[0].signature), Ok(()));
        assert_eq!(t.verifier(&e2.hash_entree, &e2.signature), Ok(()));
        // Un identifiant déjà pris ne peut pas changer de clé.
        assert_eq!(t.ajouter(ancienne, &p), Err(ErreurCle::Conflit));
    }

    // @edge — la charge relue par une valeur JSON (ce que rend `jsonb`) garde ses octets.
    #[tokio::test]
    async fn charge_relue_par_valeur_garde_son_hachage() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 1).await;
        let v: serde_json::Value = serde_json::from_slice(&c[0].charge).unwrap();
        let relue: ChargeEssai = serde_json::from_value(v).unwrap();
        assert_eq!(sha256(&octets_charge(&relue).unwrap()), c[0].hash_charge);
    }

    // @edge — date canonique : six décimales, UTC.
    #[test]
    fn date_canonique_a_six_decimales() {
        let e = enveloppe(Uuid::nil(), 1, 1);
        assert_eq!(
            date_canonique(e.survenu_le()),
            "2026-12-12T10:00:00.000000Z"
        );
    }

    const fn champs<'a>(
        h: &'a Hash32,
        t: &'a TypeMessage,
        a: &'a ActeurId,
        r: &'a Role,
    ) -> ChampsCouverts<'a> {
        ChampsCouverts {
            hash_precedent: h,
            hash_charge: h,
            agregat_type: "associe.rfc",
            agregat_id: Uuid::nil(),
            version: Version(1),
            survenu_le: OccurredAt(chrono::DateTime::UNIX_EPOCH),
            type_message: t,
            acteur: a,
            nature_acteur: NatureActeur::Personne,
            role: r,
            cause: None,
        }
    }

    fn type_essai() -> TypeMessage {
        TypeMessage::new(
            Segment::try_from("associe").unwrap(),
            Segment::try_from("rfc").unwrap(),
            NomType::try_from("Proposee").unwrap(),
            std::num::NonZeroU64::MIN,
        )
    }

    // @security — longueur préfixée : deux découpages ambigus ne collisionnent pas.
    #[test]
    fn deux_decoupages_ambigus_ne_collisionnent_pas() {
        // `type_message` et `acteur` sont adjacents : « …/1 » + « 1x » et « …/11 » + « x » donnent
        // les mêmes octets sans préfixe de longueur.
        let h = Hash32([7; 32]);
        let r = Role::try_from("associe").unwrap();
        let t1 = type_essai();
        let t11 = TypeMessage::new(
            t1.module.clone(),
            t1.agregat.clone(),
            t1.nom.clone(),
            std::num::NonZeroU64::new(11).unwrap(),
        );
        let (a1, ax) = (
            ActeurId::try_from("1x").unwrap(),
            ActeurId::try_from("x").unwrap(),
        );
        assert_eq!(
            format!("{t1}{a1}"),
            format!("{t11}{ax}"),
            "le découpage est bien ambigu"
        );
        assert_ne!(
            calculer_hash_entree(&champs(&h, &t1, &a1, &r)),
            calculer_hash_entree(&champs(&h, &t11, &ax, &r))
        );
        let t = type_essai();
        // Sans cause / avec une cause : jamais le même hachage.
        let a = ActeurId::try_from("a").unwrap();
        let r = Role::try_from("associe").unwrap();
        let sans = champs(&h, &t, &a, &r);
        let avec = ChampsCouverts {
            cause: Some(MessageId(Uuid::nil())),
            ..sans
        };
        assert_ne!(calculer_hash_entree(&sans), calculer_hash_entree(&avec));
    }

    // @security — le trousseau et les erreurs ne montrent que des identifiants et des clés
    // publiques ; une signature d'une clé inconnue est refusée comme telle.
    #[tokio::test]
    async fn cle_inconnue_et_signature_invalide() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 1).await;
        assert_eq!(
            Trousseau::new().verifier(&c[0].hash_entree, &c[0].signature),
            Err(ErreurVerification::CleInconnue)
        );
        // Même identifiant, autre clé : la signature ne passe pas.
        let autre = SignataireEssai::new().trousseau();
        assert_eq!(
            autre.verifier(&c[0].hash_entree, &c[0].signature),
            Err(ErreurVerification::SignatureInvalide)
        );
        let mut t = s.trousseau();
        let mut sig = c[0].signature.clone();
        sig.octets[0] ^= 1;
        assert_eq!(
            t.verifier(&c[0].hash_entree, &sig),
            Err(ErreurVerification::SignatureInvalide)
        );
        sig.octets.truncate(10);
        assert_eq!(
            t.verifier(&c[0].hash_entree, &sig),
            Err(ErreurVerification::SignatureInvalide)
        );
        assert_eq!(
            t.ajouter(CleId::try_from("x").unwrap(), &[1, 2]),
            Err(ErreurCle::HorsForme)
        );
    }

    proptest! {
        // @edge — propriété : deux enveloppes différentes sur un seul champ couvert donnent deux
        // hachages différents.
        #[test]
        fn un_seul_champ_change_le_hachage_change(champ in 0usize..11, x in 1u64..u64::MAX) {
            let h = Hash32([1; 32]);
            let t = type_essai();
            let a = ActeurId::try_from("sujet-1").unwrap();
            let r = Role::try_from("associe").unwrap();
            let base = champs(&h, &t, &a, &r);
            let mut octets = [0u8; 32];
            octets[..8].copy_from_slice(&x.to_be_bytes());
            let h2 = Hash32(octets);
            let t2 = TypeMessage::new(t.module.clone(), t.agregat.clone(), t.nom.clone(),
                std::num::NonZeroU64::new(x.saturating_add(1)).unwrap());
            let a2 = ActeurId::try_from(format!("sujet-{x}x")).unwrap();
            let r2 = Role::try_from(format!("r{x}")).unwrap();
            let autre = match champ {
                0 => ChampsCouverts { hash_precedent: &h2, ..base },
                1 => ChampsCouverts { hash_charge: &h2, ..base },
                2 => ChampsCouverts { agregat_type: "associe.conflit", ..base },
                3 => ChampsCouverts { agregat_id: Uuid::from_u128(u128::from(x)), ..base },
                4 => ChampsCouverts { version: Version(x.saturating_add(1)), ..base },
                5 => ChampsCouverts {
                    survenu_le: OccurredAt(chrono::DateTime::from_timestamp_micros(
                        i64::try_from(x % (1 << 50)).unwrap() + 1).unwrap()),
                    ..base
                },
                6 => ChampsCouverts { type_message: &t2, ..base },
                7 => ChampsCouverts { acteur: &a2, ..base },
                8 => ChampsCouverts {
                    nature_acteur: if x % 2 == 0 { NatureActeur::Agent } else { NatureActeur::Service },
                    ..base
                },
                9 => ChampsCouverts { role: &r2, ..base },
                _ => ChampsCouverts { cause: Some(MessageId(Uuid::from_u128(u128::from(x)))), ..base },
            };
            prop_assert_ne!(calculer_hash_entree(&base), calculer_hash_entree(&autre));
        }
    }
}

#[cfg(test)]
mod tests_verification {
    use super::essai::*;
    use super::*;
    use uuid::Uuid;

    fn retouche(e: &EntreeAudit, champ: &str, valeur: serde_json::Value) -> EntreeAudit {
        let mut v = serde_json::to_value(&e.enveloppe).unwrap();
        v[champ] = valeur;
        EntreeAudit {
            enveloppe: serde_json::from_value(v).unwrap(),
            ..e.clone()
        }
    }

    const fn rompue(version: u64, raison: RaisonRupture) -> Verdict {
        Verdict::Rompue {
            version: Version(version),
            raison,
        }
    }

    // @happy — chaîne intacte : nombre d'entrées et dernier hachage.
    #[tokio::test]
    async fn chaine_intacte() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 3).await;
        assert_eq!(
            verifier_chaine(&c[0].flux(), &c, &s.trousseau()),
            Verdict::Intacte {
                entrees: 3,
                dernier_hash: Some(c[2].hash_entree)
            }
        );
    }

    // @edge — chaîne vide ; une seule entrée.
    #[tokio::test]
    async fn chaine_vide_et_une_entree() {
        let s = SignataireEssai::new();
        let c = chaine(&s, 1).await;
        let t = s.trousseau();
        assert_eq!(
            verifier_chaine(&c[0].flux(), &[], &t),
            Verdict::Intacte {
                entrees: 0,
                dernier_hash: None
            }
        );
        assert_eq!(
            verifier_chaine(&c[0].flux(), &c, &t),
            Verdict::Intacte {
                entrees: 1,
                dernier_hash: Some(c[0].hash_entree)
            }
        );
    }

    // @negative — chaque champ couvert retouché sur l'entrée 2 rompt la chaîne, avec sa raison.
    #[tokio::test]
    async fn retouche_de_chaque_champ_couvert() {
        let s = SignataireEssai::new();
        let t = s.trousseau();
        let c = chaine(&s, 3).await;
        let flux = c[0].flux();
        let cas: Vec<(&str, serde_json::Value, RaisonRupture)> = vec![
            (
                "survenu_le",
                "2026-12-12T10:00:01Z".into(),
                RaisonRupture::Entree,
            ),
            ("acteur", "sujet-fictif-2".into(), RaisonRupture::Entree),
            ("nature_acteur", "agent".into(), RaisonRupture::Entree),
            ("role", "observateur".into(), RaisonRupture::Entree),
            (
                "cause",
                Uuid::from_u128(99).to_string().into(),
                RaisonRupture::Entree,
            ),
            (
                "type_message",
                serde_json::json!({"module": "associe", "agregat": "rfc", "nom": "Retiree", "version": 1}),
                RaisonRupture::Entree,
            ),
            (
                "agregat_id",
                Uuid::nil().to_string().into(),
                RaisonRupture::Entree,
            ),
            ("agregat_version", 4.into(), RaisonRupture::TrouDeVersion),
        ];
        for (champ, valeur, raison) in cas {
            let mut r = c.clone();
            r[1] = retouche(&r[1], champ, valeur);
            assert_eq!(verifier_chaine(&flux, &r, &t), rompue(2, raison), "{champ}");
        }
        // Charge retouchée ; charge et `hash_charge` retouchés ensemble ; précédent retouché.
        let mut r = c.clone();
        r[1].charge = b"{\"objet\":null,\"rang\":0}".to_vec();
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(2, RaisonRupture::Charge)
        );
        r[1].hash_charge = sha256(&r[1].charge);
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(2, RaisonRupture::Entree)
        );
        let mut r = c.clone();
        r[1].hash_precedent = Hash32([9; 32]);
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(2, RaisonRupture::Precedent)
        );
        let mut r = c;
        r[2].hash_entree = Hash32([9; 32]);
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(3, RaisonRupture::Entree)
        );
    }

    // @negative — suppression et insertion.
    #[tokio::test]
    async fn suppression_et_insertion() {
        let s = SignataireEssai::new();
        let t = s.trousseau();
        let c = chaine(&s, 3).await;
        let flux = c[0].flux();
        let sans_milieu = vec![c[0].clone(), c[2].clone()];
        assert_eq!(
            verifier_chaine(&flux, &sans_milieu, &t),
            rompue(2, RaisonRupture::TrouDeVersion)
        );
        let doublee = vec![c[0].clone(), c[1].clone(), c[1].clone(), c[2].clone()];
        assert_eq!(
            verifier_chaine(&flux, &doublee, &t),
            rompue(3, RaisonRupture::TrouDeVersion)
        );
        // Insertion d'une entrée valide d'un autre flux, au bon rang.
        let autre = chaine(&s, 2).await;
        let melee = vec![c[0].clone(), autre[1].clone(), c[2].clone()];
        assert_eq!(
            verifier_chaine(&flux, &melee, &t),
            rompue(2, RaisonRupture::Entree)
        );
    }

    // @security — chaîne entièrement recalculée sans la clé → `signature` ; clé inconnue.
    #[tokio::test]
    async fn chaine_recalculee_sans_la_cle_et_cle_inconnue() {
        let s = SignataireEssai::new();
        let t = s.trousseau();
        let c = chaine(&s, 3).await;
        let flux = c[0].flux();
        // Le faussaire retouche l'acteur de l'entrée 2 et recalcule tous les hachages en aval ;
        // il ne peut que recopier les anciennes signatures.
        let mut r = c.clone();
        r[1] = retouche(&r[1], "acteur", "sujet-fictif-3".into());
        let mut precedent = r[0].hash_entree;
        for e in r.iter_mut().skip(1) {
            e.hash_precedent = precedent;
            e.hash_entree = e.recalculer_hash_entree();
            precedent = e.hash_entree;
        }
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(2, RaisonRupture::Signature)
        );
        // Une entrée signée par une clé que le trousseau ne connaît pas.
        let intrus = SignataireEssai::new();
        let mut r = c.clone();
        r[2].signature = intrus.signer(&r[2].hash_entree).await.unwrap();
        r[2].signature.cle_id = CleId::try_from("intrus-1").unwrap();
        assert_eq!(
            verifier_chaine(&flux, &r, &t),
            rompue(3, RaisonRupture::CleInconnue)
        );
    }
}
