//! Registre des clés publiques et ancre de zone 3 (ADR-011, consigne du PO du 2026-12-12).
//!
//! La chaîne d'audit reste vérifiable si le signataire est scellé ou perdu (perte du VPS) : la
//! vérification ne lit que le magasin et ce registre, jamais le signataire en ligne. Les clés
//! publiques Ed25519 de chaque version de clé y sont consignées une fois, en ajout seul, à côté de
//! l'audit. L'ancre copie le dernier hachage d'un flux **et** les clés publiques qui le vérifient,
//! pour un dépôt hors site (zone 3) ; l'écriture effective (Garage) vient du terrain, derrière le
//! port [`DepotAncre`].

use async_trait::async_trait;
use thiserror::Error;

use crate::audit::{CleId, Trousseau, Verdict, verifier_chaine};
use crate::event_store::{Hash32, StreamId, Version};
use crate::faits::{ErreurMagasin, LectureAudit};

/// Refus ou panne du registre des clés publiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurRegistre {
    /// L'identifiant est déjà consigné avec une autre clé : le registre ne réécrit jamais.
    #[error("identifiant de clé déjà consigné avec une autre clé")]
    Conflit,
    /// Une clé stockée ne se relit pas en clé Ed25519.
    #[error("clé publique consignée illisible")]
    Illisible,
    #[error("registre des clés indisponible")]
    Indisponible,
}

/// Registre des clés publiques de signature (ajout seul).
#[async_trait]
pub trait RegistreCles: Send + Sync {
    /// Consigne une clé publique. Rejouer la même clé sous le même identifiant ne change rien.
    ///
    /// # Errors
    /// [`ErreurRegistre::Conflit`] si l'identifiant porte déjà une autre clé ;
    /// [`ErreurRegistre::Indisponible`].
    async fn consigner(&self, id: &CleId, publique: [u8; 32]) -> Result<(), ErreurRegistre>;

    /// Toutes les clés consignées.
    ///
    /// # Errors
    /// [`ErreurRegistre::Indisponible`].
    async fn toutes(&self) -> Result<Vec<(CleId, [u8; 32])>, ErreurRegistre>;
}

/// Consigne au registre chaque clé d'un trousseau lu chez le signataire ; rend leur nombre.
///
/// # Errors
/// Celles de [`RegistreCles::consigner`].
pub async fn archiver(
    registre: &dyn RegistreCles,
    trousseau: &Trousseau,
) -> Result<usize, ErreurRegistre> {
    let mut n = 0;
    for (id, publique) in trousseau.cles() {
        registre.consigner(id, publique).await?;
        n += 1;
    }
    Ok(n)
}

/// Le trousseau reconstruit depuis le registre seul.
///
/// # Errors
/// [`ErreurRegistre::Illisible`] si une clé consignée n'est pas une clé Ed25519 ;
/// celles de [`RegistreCles::toutes`].
pub async fn trousseau_archive(registre: &dyn RegistreCles) -> Result<Trousseau, ErreurRegistre> {
    let mut t = Trousseau::new();
    for (id, publique) in registre.toutes().await? {
        t.ajouter(id, &publique)
            .map_err(|_| ErreurRegistre::Illisible)?;
    }
    Ok(t)
}

/// La vérification d'un flux n'a pas pu se faire (rien n'est conclu sur la chaîne).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurVerification {
    #[error(transparent)]
    Magasin(#[from] ErreurMagasin),
    #[error(transparent)]
    Registre(#[from] ErreurRegistre),
}

/// Rejoue un flux sur le magasin et le registre seuls : aucun signataire n'est consulté.
///
/// Une signature dont la clé manque au registre rompt la chaîne (`CleInconnue`).
///
/// # Errors
/// Magasin ou registre indisponible ou illisible.
pub async fn verifier_flux(
    lecture: &dyn LectureAudit,
    registre: &dyn RegistreCles,
    flux: &StreamId,
) -> Result<Verdict, ErreurVerification> {
    let trousseau = trousseau_archive(registre).await?;
    let entrees = lecture.charger(flux).await?;
    Ok(verifier_chaine(flux, &entrees, &trousseau))
}

/// Copie hors site d'un flux vérifié : son dernier hachage et les clés publiques qui le vérifient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ancre {
    pub flux: StreamId,
    /// Version de la dernière entrée (`Version::INITIAL` pour un flux vide).
    pub version: Version,
    /// Hachage de la dernière entrée (`Hash32::GENESIS` pour un flux vide).
    pub dernier_hash: Hash32,
    /// Les clés publiques consignées au moment de l'ancrage.
    pub cles: Vec<(CleId, [u8; 32])>,
}

/// Échec du dépôt d'une ancre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurDepot {
    #[error("dépôt d'ancre indisponible")]
    Indisponible,
}

/// Dépôt des ancres en zone 3 (Garage, côté terrain).
#[async_trait]
pub trait DepotAncre: Send + Sync {
    /// Dépose une ancre.
    ///
    /// # Errors
    /// [`ErreurDepot::Indisponible`].
    async fn deposer(&self, ancre: Ancre) -> Result<(), ErreurDepot>;
}

/// L'ancrage n'a pas eu lieu.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurAncrer {
    #[error(transparent)]
    Verification(#[from] ErreurVerification),
    /// On n'ancre jamais une chaîne rompue : l'ancre attesterait un état falsifié.
    #[error("chaîne rompue : rien n'est ancré")]
    ChaineRompue(Verdict),
    #[error(transparent)]
    Depot(#[from] ErreurDepot),
}

/// Vérifie un flux sur le registre, puis en dépose l'ancre.
///
/// # Errors
/// [`ErreurAncrer::ChaineRompue`] si la chaîne ne vérifie pas ; pannes du magasin, du registre ou
/// du dépôt.
pub async fn ancrer(
    lecture: &dyn LectureAudit,
    registre: &dyn RegistreCles,
    depot: &dyn DepotAncre,
    flux: &StreamId,
) -> Result<Ancre, ErreurAncrer> {
    let verdict = verifier_flux(lecture, registre, flux).await?;
    let Verdict::Intacte {
        entrees,
        dernier_hash,
    } = verdict
    else {
        return Err(ErreurAncrer::ChaineRompue(verdict));
    };
    let ancre = Ancre {
        flux: flux.clone(),
        version: Version(entrees),
        dernier_hash: dernier_hash.unwrap_or(Hash32::GENESIS),
        cles: registre.toutes().await.map_err(ErreurVerification::from)?,
    };
    depot.deposer(ancre.clone()).await?;
    Ok(ancre)
}
