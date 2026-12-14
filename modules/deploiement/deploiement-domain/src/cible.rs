//! La cible d'un déploiement et les motifs d'échec de l'exécutant.
//!
//! Cible : application, révision, environnement, substrat (ADR-019 § 1 et précision 2). Toutes
//! les valeurs sont fermées : aucun texte libre n'entre dans le domaine (règle de la lettre).
//!
//! Le domaine ne dépend pas du contrat (gate `verify`, V2) : ces types en sont le reflet, convertis
//! par le cas d'usage (`deploiement-application`, module `repli`).

use crate::ErreurDomaine;

/// Application déployable, liste fermée (attente-l1, L1-1, décidée par le PO le 2026-12-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Application {
    KongruenzTranche,
    Taginy,
    Carnet,
}

/// Environnement visé (ADR-015, décision A10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Environnement {
    Dev,
    Staging,
    Production,
}

/// Substrat visé (ADR-018).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Substrat {
    PosteK3d,
    VpsK3d,
    VpsK3s,
    GrappeK3s,
    ZonesEclatees,
    Federation,
}

/// Motif d'échec rendu par l'exécutant : les six motifs fermés du contrat (attente-l1, L1-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotifEchec {
    RevisionIntrouvable,
    ReconciliationEchouee,
    PointIrreversible,
    SubstratDifferent,
    ChaineRompue,
    DepotNonConforme,
}

impl MotifEchec {
    /// Les six motifs, et aucun autre.
    pub const TOUS: [Self; 6] = [
        Self::RevisionIntrouvable,
        Self::ReconciliationEchouee,
        Self::PointIrreversible,
        Self::SubstratDifferent,
        Self::ChaineRompue,
        Self::DepotNonConforme,
    ];
}

/// Révision Git : un commit complet, 40 hexadécimaux minuscules ; jamais une branche ni un
/// préfixe (ADR-019 § 1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Revision(String);

impl Revision {
    /// La révision sous sa forme écrite.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Revision {
    type Error = ErreurDomaine;

    fn try_from(s: &str) -> Result<Self, ErreurDomaine> {
        if s.len() == 40
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            Ok(Self(s.to_owned()))
        } else {
            Err(ErreurDomaine::RevisionHorsForme)
        }
    }
}

/// La cible complète d'une demande, répétée par le consentement (attente-l1, L1-3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cible {
    pub application: Application,
    pub revision: Revision,
    pub environnement: Environnement,
    pub substrat: Substrat,
}

#[cfg(test)]
mod tests {
    use super::*;

    // @negative — une révision n'est qu'un commit complet : ni branche, ni préfixe, ni majuscule.
    #[test]
    fn revision_hors_forme_refusee() {
        let bonne = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(
            Revision::try_from(bonne).map(|r| r.as_str().to_owned()),
            Ok(bonne.to_owned())
        );
        for mauvaise in [
            "main",
            "0123456",
            "0123456789ABCDEF0123456789ABCDEF01234567",
            "0123456789abcdef0123456789abcdef012345678",
            "0123456789abcdef0123456789abcdef0123456g",
            "",
        ] {
            assert_eq!(
                Revision::try_from(mauvaise),
                Err(ErreurDomaine::RevisionHorsForme),
                "{mauvaise}"
            );
        }
    }

    // @edge — la liste des motifs est fermée à six (attente-l1, L1-4).
    #[test]
    fn six_motifs_et_aucun_autre() {
        assert_eq!(MotifEchec::TOUS.len(), 6);
        for (i, a) in MotifEchec::TOUS.iter().enumerate() {
            for b in &MotifEchec::TOUS[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
