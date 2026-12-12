//! Agrégat `Proposition` : une proposition de RFC, reconstruite par repli de ses faits
//! (ADR-011), et ses fonctions de décision (FR-010 à FR-012).
//!
//! Le domaine ne connaît ni la charge transportée ni le contrat : une proposition est l'ensemble
//! des positions courantes de ses associés (une voix chacun). Les règles « second acte » sont lues
//! dans [`crate::regles::TABLE_DES_ACTES`]. La nature d'acteur est vérifiée ici, avant toute autre
//! règle : un agent ne propose, ne consent ni n'objecte (SEC-002, ADR-012).

use std::collections::BTreeMap;

use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur};
use kongruenz_kernel::event_store::Version;

use crate::conflit::Conflit;
use crate::regles::{self, Acte, Effet, MotifObjection, Position};
use crate::{Decision, ErreurDomaine, ErreurRepli, exiger_personne};

/// Un fait d'une proposition, tel que le domaine le replie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaitProposition {
    /// La proposition est ouverte.
    Proposee,
    /// L'associé consent.
    ConsentementDonne { associe: ActeurId },
    /// L'associé objecte, pour un motif de la liste fermée.
    ObjectionLevee {
        associe: ActeurId,
        motif: MotifObjection,
    },
}

/// État d'une proposition, tel que la vue l'affiche (contrat : `Fait.etat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EtatProposition {
    /// Aucune position exprimée.
    Ouverte,
    /// Au moins un consentement, aucune objection courante.
    Consentie,
    /// Au moins une objection courante.
    Objectee,
}

/// Ce que cite une proposition : rien, ou un conflit (FR-014). `Conflit(None)` : le conflit cité
/// est inconnu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Citation<'a> {
    Aucune,
    Conflit(Option<&'a Conflit>),
}

/// Une proposition de RFC, repliée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposition {
    version: Version,
    /// Position courante de chaque associé, et la version du fait qui l'a posée.
    positions: BTreeMap<ActeurId, (Position, Version)>,
}

impl Proposition {
    /// Replie une suite de faits, dans l'ordre des versions. Aucun fait : aucune proposition.
    ///
    /// # Errors
    /// [`ErreurRepli`] si la suite ne commence pas par `Proposee` ou en contient une seconde.
    pub fn replier<'a>(
        faits: impl IntoIterator<Item = &'a FaitProposition>,
    ) -> Result<Option<Self>, ErreurRepli> {
        let mut p: Option<Self> = None;
        for f in faits {
            p = Some(match p {
                None if *f == FaitProposition::Proposee => Self {
                    version: Version::INITIAL.next(),
                    positions: BTreeMap::new(),
                },
                None => return Err(ErreurRepli::PremierFaitAttendu),
                Some(mut p) => {
                    p.appliquer(f)?;
                    p
                }
            });
        }
        Ok(p)
    }

    /// Applique le fait suivant.
    ///
    /// # Errors
    /// [`ErreurRepli::SecondeOuverture`] pour un second `Proposee`.
    pub fn appliquer(&mut self, f: &FaitProposition) -> Result<(), ErreurRepli> {
        let version = self.version.next();
        match f {
            FaitProposition::Proposee => return Err(ErreurRepli::SecondeOuverture),
            FaitProposition::ConsentementDonne { associe } => {
                self.positions
                    .insert(associe.clone(), (Position::Consentement, version));
            }
            FaitProposition::ObjectionLevee { associe, motif } => {
                self.positions
                    .insert(associe.clone(), (Position::Objection(*motif), version));
            }
        }
        self.version = version;
        Ok(())
    }

    /// Ouvrir une proposition (FR-010). Une proposition qui cite un conflit ne s'ouvre que si ce
    /// conflit a été escaladé par une décision humaine (FR-014, DoD-6).
    ///
    /// # Errors
    /// Acteur non humain ; proposition déjà ouverte sous cet identifiant ; conflit cité inconnu
    /// ou non escaladé.
    pub fn proposer(
        existante: Option<&Self>,
        nature: NatureActeur,
        citation: Citation<'_>,
    ) -> Result<FaitProposition, ErreurDomaine> {
        exiger_personne(nature)?;
        if existante.is_some() {
            return Err(ErreurDomaine::ObjetExistant);
        }
        if let Citation::Conflit(cite) = citation {
            if !cite.is_some_and(Conflit::est_escalade) {
                return Err(ErreurDomaine::ConflitNonEscalade);
            }
        }
        Ok(FaitProposition::Proposee)
    }

    /// Consentir (FR-011). Un second consentement du même associé est sans effet.
    ///
    /// # Errors
    /// Acteur non humain ; proposition inconnue.
    pub fn consentir(
        existante: Option<&Self>,
        associe: &ActeurId,
        nature: NatureActeur,
    ) -> Result<Decision<FaitProposition>, ErreurDomaine> {
        exiger_personne(nature)?;
        let p = existante.ok_or(ErreurDomaine::ObjetInconnu)?;
        Ok(p.decider(associe, Acte::Consentir, None, || {
            FaitProposition::ConsentementDonne {
                associe: associe.clone(),
            }
        }))
    }

    /// Objecter, pour un motif de la liste fermée (FR-012).
    ///
    /// # Errors
    /// Acteur non humain ; proposition inconnue.
    pub fn objecter(
        existante: Option<&Self>,
        associe: &ActeurId,
        nature: NatureActeur,
        motif: MotifObjection,
    ) -> Result<Decision<FaitProposition>, ErreurDomaine> {
        exiger_personne(nature)?;
        let p = existante.ok_or(ErreurDomaine::ObjetInconnu)?;
        Ok(p.decider(associe, Acte::Objecter, Some(motif), || {
            FaitProposition::ObjectionLevee {
                associe: associe.clone(),
                motif,
            }
        }))
    }

    fn decider(
        &self,
        associe: &ActeurId,
        acte: Acte,
        motif: Option<MotifObjection>,
        fait: impl FnOnce() -> FaitProposition,
    ) -> Decision<FaitProposition> {
        let courante = self.positions.get(associe).copied();
        let situation = regles::situation(courante.map(|(p, _)| p), motif);
        match (regles::effet(situation, acte), courante) {
            (Effet::SansEffet, Some((_, version))) => Decision::SansEffet { version },
            _ => Decision::Fait(fait()),
        }
    }

    /// État de la proposition.
    #[must_use]
    pub fn etat(&self) -> EtatProposition {
        let positions = self.positions.values().map(|(p, _)| p);
        if positions
            .clone()
            .any(|p| matches!(p, Position::Objection(_)))
        {
            EtatProposition::Objectee
        } else if positions.count() > 0 {
            EtatProposition::Consentie
        } else {
            EtatProposition::Ouverte
        }
    }

    /// Version courante (celle du dernier fait replié).
    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    /// Position courante d'un associé.
    #[must_use]
    pub fn position(&self, associe: &ActeurId) -> Option<Position> {
        self.positions.get(associe).map(|(p, _)| *p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MotifObjection as M;

    fn associe(n: u8) -> ActeurId {
        ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap()
    }

    fn ouverte() -> Proposition {
        Proposition::replier(&[FaitProposition::Proposee])
            .unwrap()
            .unwrap()
    }

    fn appliquer(p: &mut Proposition, d: Decision<FaitProposition>) {
        match d {
            Decision::Fait(f) => p.appliquer(&f).unwrap(),
            Decision::SansEffet { .. } => {}
        }
    }

    // @happy — proposer, consentir, objecter ; l'état suit le repli.
    #[test]
    fn proposer_consentir_objecter() {
        let f = Proposition::proposer(None, NatureActeur::Personne, Citation::Aucune).unwrap();
        assert_eq!(f, FaitProposition::Proposee);
        let mut p = Proposition::replier([&f]).unwrap().unwrap();
        assert_eq!(p.etat(), EtatProposition::Ouverte);
        assert_eq!(p.version(), Version(1));
        let d = Proposition::consentir(Some(&p), &associe(1), NatureActeur::Personne).unwrap();
        assert_eq!(
            d,
            Decision::Fait(FaitProposition::ConsentementDonne {
                associe: associe(1)
            })
        );
        appliquer(&mut p, d);
        assert_eq!(p.etat(), EtatProposition::Consentie);
        let d = Proposition::objecter(Some(&p), &associe(2), NatureActeur::Personne, M::Doctrine)
            .unwrap();
        appliquer(&mut p, d);
        assert_eq!(p.etat(), EtatProposition::Objectee);
        assert_eq!(p.version(), Version(3));
        assert_eq!(
            p.position(&associe(2)),
            Some(Position::Objection(M::Doctrine))
        );
    }

    // @negative — proposition inconnue ; proposition déjà ouverte.
    #[test]
    fn proposition_inconnue_ou_deja_ouverte() {
        let personne = NatureActeur::Personne;
        assert_eq!(
            Proposition::consentir(None, &associe(1), personne),
            Err(ErreurDomaine::ObjetInconnu)
        );
        assert_eq!(
            Proposition::objecter(None, &associe(1), personne, M::Alterite),
            Err(ErreurDomaine::ObjetInconnu)
        );
        assert_eq!(
            Proposition::proposer(Some(&ouverte()), personne, Citation::Aucune),
            Err(ErreurDomaine::ObjetExistant)
        );
    }

    // @edge — un second consentement du même associé n'a aucun effet ; il renvoie la version
    // du premier.
    #[test]
    fn second_consentement_du_meme_associe_sans_effet() {
        let mut p = ouverte();
        let d = Proposition::consentir(Some(&p), &associe(1), NatureActeur::Personne).unwrap();
        appliquer(&mut p, d);
        let d = Proposition::consentir(Some(&p), &associe(1), NatureActeur::Personne).unwrap();
        assert_eq!(
            d,
            Decision::SansEffet {
                version: Version(2)
            }
        );
        // Un autre associé, lui, consent bien.
        let d = Proposition::consentir(Some(&p), &associe(2), NatureActeur::Personne).unwrap();
        assert!(matches!(d, Decision::Fait(_)));
    }

    // @edge — objection puis consentement du même associé : le dernier acte l'emporte
    // (hypothèse de la table des actes).
    #[test]
    fn objection_puis_consentement_du_meme_associe() {
        let mut p = ouverte();
        let d = Proposition::objecter(
            Some(&p),
            &associe(1),
            NatureActeur::Personne,
            M::Reversibilite,
        )
        .unwrap();
        appliquer(&mut p, d);
        assert_eq!(p.etat(), EtatProposition::Objectee);
        let d = Proposition::consentir(Some(&p), &associe(1), NatureActeur::Personne).unwrap();
        assert!(matches!(d, Decision::Fait(_)));
        appliquer(&mut p, d);
        assert_eq!(p.etat(), EtatProposition::Consentie);
        // La même objection répétée est sans effet ; un autre motif s'enregistre.
        let d = Proposition::objecter(Some(&p), &associe(1), NatureActeur::Personne, M::Doctrine)
            .unwrap();
        appliquer(&mut p, d);
        let d = Proposition::objecter(Some(&p), &associe(1), NatureActeur::Personne, M::Doctrine)
            .unwrap();
        assert_eq!(
            d,
            Decision::SansEffet {
                version: Version(4)
            }
        );
        let d = Proposition::objecter(Some(&p), &associe(1), NatureActeur::Personne, M::Alterite)
            .unwrap();
        assert!(matches!(d, Decision::Fait(_)));
    }

    // @security — un agent ou un service ne propose, ne consent ni n'objecte, même sur une
    // proposition ouverte (SEC-002).
    #[test]
    fn agent_refuse_sur_les_trois_actes() {
        let p = ouverte();
        for nature in [NatureActeur::Agent, NatureActeur::Service] {
            assert_eq!(
                Proposition::proposer(None, nature, Citation::Aucune),
                Err(ErreurDomaine::ActeurNonHumain)
            );
            assert_eq!(
                Proposition::consentir(Some(&p), &associe(1), nature),
                Err(ErreurDomaine::ActeurNonHumain)
            );
            assert_eq!(
                Proposition::objecter(Some(&p), &associe(1), nature, M::Doctrine),
                Err(ErreurDomaine::ActeurNonHumain)
            );
            // Le refus d'agent passe avant tout autre : même sur une proposition inconnue.
            assert_eq!(
                Proposition::consentir(None, &associe(1), nature),
                Err(ErreurDomaine::ActeurNonHumain)
            );
        }
    }

    // @security — citer un conflit : seulement s'il a été escaladé (DoD 6).
    #[test]
    fn citer_un_conflit_exige_son_escalade() {
        use crate::conflit::FaitConflit;
        let personne = NatureActeur::Personne;
        let signale = Conflit::replier(&[FaitConflit::Signale]).unwrap().unwrap();
        let escalade = Conflit::replier(&[FaitConflit::Signale, FaitConflit::EscaladeDecidee])
            .unwrap()
            .unwrap();
        assert_eq!(
            Proposition::proposer(None, personne, Citation::Conflit(Some(&signale))),
            Err(ErreurDomaine::ConflitNonEscalade)
        );
        assert_eq!(
            Proposition::proposer(None, personne, Citation::Conflit(None)),
            Err(ErreurDomaine::ConflitNonEscalade)
        );
        assert_eq!(
            Proposition::proposer(None, personne, Citation::Conflit(Some(&escalade))),
            Ok(FaitProposition::Proposee)
        );
    }

    // @negative — un repli qui ne commence pas par l'ouverture, ou en contient deux.
    #[test]
    fn repli_mal_forme_refuse() {
        let c = FaitProposition::ConsentementDonne {
            associe: associe(1),
        };
        assert_eq!(
            Proposition::replier([&c]),
            Err(ErreurRepli::PremierFaitAttendu)
        );
        assert_eq!(
            Proposition::replier([&FaitProposition::Proposee, &FaitProposition::Proposee]),
            Err(ErreurRepli::SecondeOuverture)
        );
        assert_eq!(Proposition::replier([]), Ok(None));
    }
}
