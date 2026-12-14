//! La table des actes d'une demande de déploiement : **le** seul point où vivent les règles du
//! domaine (ADR-019 ; architecture § 1). Une ligne par acte :
//!
//! - les natures d'acteur admises (ADR-012 : personne, agent, service) ;
//! - l'effet de l'acte selon la situation de la demande (enregistrer un fait, rester sans effet,
//!   ou refuser) ;
//! - les gardes jugées quand l'acte n'est pas refusé par la situation (cible identique,
//!   maker-checker, cible du constat) ;
//! - la source de la ligne : un ADR, ou un point du registre `docs/pilotage/attente-l2.md`.
//!
//! L'ordre de jugement est fixe : nature, puis situation, puis gardes. Changer une règle, c'est
//! changer une ligne de cette table, et rien d'autre ; le cas d'usage en tire aussi l'exigence
//! « personne seulement » du noyau ([`exige_personne`]), sans seconde source.

use kongruenz_kernel::enveloppe::NatureActeur;

use crate::ErreurDomaine;

/// Un acte sur une demande : une commande du contrat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Acte {
    Demander,
    Autoriser,
    ConstaterApplication,
    ConstaterEchec,
}

impl Acte {
    /// Les quatre actes.
    pub const TOUS: [Self; 4] = [
        Self::Demander,
        Self::Autoriser,
        Self::ConstaterApplication,
        Self::ConstaterEchec,
    ];
}

/// La situation d'une demande, vue depuis l'acte reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Situation {
    /// Aucun fait sous cet identifiant.
    Absente,
    Demandee,
    Autorisee,
    Appliquee,
    Echouee,
}

impl Situation {
    /// Les cinq situations.
    pub const TOUTES: [Self; 5] = [
        Self::Absente,
        Self::Demandee,
        Self::Autorisee,
        Self::Appliquee,
        Self::Echouee,
    ];
}

/// L'effet d'un acte dans une situation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effet {
    /// Un nouveau fait, si les gardes passent.
    Enregistrer,
    /// Aucun fait : l'acte est déjà tenu (si les gardes passent).
    SansEffet,
    /// Refus, sans juger les gardes.
    Refuser(ErreurDomaine),
}

/// Une garde, jugée par l'agrégat contre la demande repliée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Garde {
    /// La cible consentie est identique à celle de la demande, champ par champ (attente-l1,
    /// L1-3).
    CibleIdentique,
    /// Maker-checker (ADR-010) : si une personne a déposé la demande, une autre personne
    /// l'autorise (attente-l2, L2-1).
    AutreQueLeDemandeur,
    /// Le constat d'application nomme la révision et le substrat autorisés (attente-l2, L2-4).
    RevisionEtSubstratAutorises,
}

/// Une ligne de la table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regle {
    pub acte: Acte,
    pub natures: &'static [NatureActeur],
    pub effets: [(Situation, Effet); 5],
    pub gardes: &'static [Garde],
    pub source: &'static str,
}

use Effet::{Enregistrer, Refuser, SansEffet};
use ErreurDomaine::{NonAutorisee, ObjetClos, ObjetExistant, ObjetInconnu};
use Situation::{Absente, Appliquee, Autorisee, Demandee, Echouee};

/// La table, une ligne par acte.
pub const TABLE_DES_ACTES: [Regle; 4] = [
    Regle {
        acte: Acte::Demander,
        // ADR-019 § 2 : une demande d'agent est une proposition. Personne : attente-l2, L2-2.
        natures: &[NatureActeur::Agent, NatureActeur::Personne],
        effets: [
            (Absente, Enregistrer),
            (Demandee, Refuser(ObjetExistant)),
            (Autorisee, Refuser(ObjetExistant)),
            (Appliquee, Refuser(ObjetExistant)),
            (Echouee, Refuser(ObjetExistant)),
        ],
        gardes: &[],
        source: "ADR-019 § 1 et § 2 ; attente-l2 L2-2",
    },
    Regle {
        acte: Acte::Autoriser,
        // ADR-019 § 2 : un humain nommé, avec son jeton.
        natures: &[NatureActeur::Personne],
        effets: [
            (Absente, Refuser(ObjetInconnu)),
            (Demandee, Enregistrer),
            // Une seconde autorisation identique ne dit rien de plus (attente-l2, L2-3).
            (Autorisee, SansEffet),
            (Appliquee, Refuser(ObjetClos)),
            (Echouee, Refuser(ObjetClos)),
        ],
        gardes: &[Garde::CibleIdentique, Garde::AutreQueLeDemandeur],
        source: "ADR-019 § 2 ; attente-l1 L1-3 ; ADR-010, attente-l2 L2-1 et L2-3",
    },
    Regle {
        acte: Acte::ConstaterApplication,
        // ADR-019 § 3 : le jeton machine de l'exécutant.
        natures: &[NatureActeur::Service],
        effets: [
            (Absente, Refuser(ObjetInconnu)),
            (Demandee, Refuser(NonAutorisee)),
            (Autorisee, Enregistrer),
            (Appliquee, Refuser(ObjetClos)),
            (Echouee, Refuser(ObjetClos)),
        ],
        gardes: &[Garde::RevisionEtSubstratAutorises],
        source: "ADR-019 § 3 et précision 3 ; attente-l2 L2-4",
    },
    Regle {
        acte: Acte::ConstaterEchec,
        natures: &[NatureActeur::Service],
        effets: [
            (Absente, Refuser(ObjetInconnu)),
            (Demandee, Refuser(NonAutorisee)),
            (Autorisee, Enregistrer),
            (Appliquee, Refuser(ObjetClos)),
            (Echouee, Refuser(ObjetClos)),
        ],
        // Pas de garde de substrat : `substrat_different` doit rester rendable (attente-l2, L2-4).
        gardes: &[],
        source: "ADR-019 § 3 ; attente-l1 L1-4 ; attente-l2 L2-4",
    },
];

/// Ce qu'il reste à faire d'un acte admis : enregistrer ou rester sans effet, après les gardes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admis {
    pub effet: Effet,
    pub gardes: &'static [Garde],
}

/// La ligne d'un acte.
#[must_use]
pub fn regle(acte: Acte) -> Option<&'static Regle> {
    TABLE_DES_ACTES.iter().find(|r| r.acte == acte)
}

/// L'effet d'un acte dans une situation, lu dans la table (le repli s'en sert aussi).
#[must_use]
pub fn effet(acte: Acte, situation: Situation) -> Option<Effet> {
    regle(acte)?
        .effets
        .iter()
        .find(|(s, _)| *s == situation)
        .map(|(_, e)| *e)
}

/// Juge un acte par la table : nature, puis situation. Les gardes restent à juger par l'agrégat.
///
/// # Errors
/// [`ErreurDomaine::NatureNonAdmise`] (et pour un acte absent de la table, qui ne peut pas
/// arriver : testé exhaustif) ; le refus de la situation.
pub fn juger(
    acte: Acte,
    nature: NatureActeur,
    situation: Situation,
) -> Result<Admis, ErreurDomaine> {
    let r = regle(acte).ok_or(ErreurDomaine::NatureNonAdmise)?;
    if !r.natures.contains(&nature) {
        return Err(ErreurDomaine::NatureNonAdmise);
    }
    match effet(acte, situation) {
        Some(Refuser(e)) => Err(e),
        Some(effet) => Ok(Admis {
            effet,
            gardes: r.gardes,
        }),
        // Table exhaustive (testé) : on refuse plutôt que de paniquer.
        None => Err(ErreurDomaine::ObjetClos),
    }
}

/// Vrai si l'acte n'est admis que d'une personne : le cas d'usage en tire l'exigence
/// `personne_seulement` du noyau (ADR-012), sans la recopier.
#[must_use]
pub fn exige_personne(acte: Acte) -> bool {
    regle(acte).is_some_and(|r| r.natures == [NatureActeur::Personne])
}

#[cfg(test)]
mod tests {
    use super::*;

    // @edge — la table est exhaustive : une ligne par acte, une case par situation, sans doublon.
    #[test]
    fn la_table_est_exhaustive_et_sans_doublon() {
        assert_eq!(TABLE_DES_ACTES.len(), Acte::TOUS.len());
        for a in Acte::TOUS {
            assert_eq!(
                TABLE_DES_ACTES.iter().filter(|r| r.acte == a).count(),
                1,
                "{a:?}"
            );
            let r = regle(a).unwrap();
            for s in Situation::TOUTES {
                assert_eq!(
                    r.effets.iter().filter(|(x, _)| *x == s).count(),
                    1,
                    "{a:?} × {s:?}"
                );
            }
            assert!(!r.natures.is_empty() && !r.source.is_empty());
        }
    }

    // @security — natures admises : agent et personne demandent ; seule une personne autorise ;
    // seul un service constate (ADR-019 § 2 et § 3, SEC-002).
    #[test]
    fn natures_admises_par_acte() {
        use NatureActeur::{Agent, Personne, Service};
        let admis = |a, n| juger(a, n, Situation::Absente) != Err(ErreurDomaine::NatureNonAdmise);
        assert!(admis(Acte::Demander, Agent));
        assert!(admis(Acte::Demander, Personne));
        assert!(!admis(Acte::Demander, Service));
        assert!(admis(Acte::Autoriser, Personne));
        assert!(!admis(Acte::Autoriser, Agent));
        assert!(!admis(Acte::Autoriser, Service));
        for a in [Acte::ConstaterApplication, Acte::ConstaterEchec] {
            assert!(admis(a, Service));
            assert!(!admis(a, Agent));
            assert!(!admis(a, Personne));
        }
    }

    // @security — seul `Autoriser` exige une personne au noyau ; une demande d'agent n'est pas
    // refusée par l'habilitation (ADR-019 § 2, attente-l1 L1-5).
    #[test]
    fn seul_autoriser_exige_une_personne() {
        assert!(exige_personne(Acte::Autoriser));
        assert!(!exige_personne(Acte::Demander));
        assert!(!exige_personne(Acte::ConstaterApplication));
        assert!(!exige_personne(Acte::ConstaterEchec));
    }

    // @negative — un constat avant l'autorisation est refusé, quelle que soit sa forme.
    #[test]
    fn constat_avant_autorisation_refuse() {
        for a in [Acte::ConstaterApplication, Acte::ConstaterEchec] {
            assert_eq!(
                juger(a, NatureActeur::Service, Situation::Demandee),
                Err(ErreurDomaine::NonAutorisee)
            );
            assert_eq!(
                juger(a, NatureActeur::Service, Situation::Absente),
                Err(ErreurDomaine::ObjetInconnu)
            );
        }
    }

    // @edge — états finaux : plus rien ne s'enregistre après `Appliquee` ou `Echouee`.
    #[test]
    fn etats_finaux_clos() {
        for s in [Situation::Appliquee, Situation::Echouee] {
            assert_eq!(
                juger(Acte::Autoriser, NatureActeur::Personne, s),
                Err(ErreurDomaine::ObjetClos)
            );
            for a in [Acte::ConstaterApplication, Acte::ConstaterEchec] {
                assert_eq!(
                    juger(a, NatureActeur::Service, s),
                    Err(ErreurDomaine::ObjetClos)
                );
            }
        }
    }
}
