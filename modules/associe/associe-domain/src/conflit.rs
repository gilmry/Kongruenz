//! Agrégat `Conflit` : un signal de conflit (OPCON), puis la décision d'escalade d'un humain
//! nommé (ADCON), FR-013 et FR-014, DoD-6.
//!
//! Un signal n'entraîne rien par lui-même : seul [`Conflit::decider_escalade`], appelé pour une
//! personne, fait passer le conflit à l'état escaladé. Le décideur n'est pas dans le fait du
//! domaine : il vit dans l'enveloppe du fait (acteur et rôle), chaînée par l'audit (ADR-011).

use kongruenz_kernel::enveloppe::NatureActeur;
use kongruenz_kernel::event_store::Version;

use crate::{ErreurDomaine, ErreurRepli, exiger_personne};

/// Un fait d'un conflit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaitConflit {
    /// Le conflit est signalé (OPCON).
    Signale,
    /// Un humain nommé a décidé l'escalade (ADCON).
    EscaladeDecidee,
}

/// État d'un conflit (contrat : `Fait.etat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EtatConflit {
    /// Signalé, aucune décision.
    EnAttenteDeDecision,
    /// Escaladé par une décision humaine.
    Escalade,
}

/// Un conflit, replié.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conflit {
    version: Version,
    etat: EtatConflit,
}

impl Conflit {
    /// Replie une suite de faits, dans l'ordre des versions. Aucun fait : aucun conflit.
    ///
    /// # Errors
    /// [`ErreurRepli`] si la suite ne commence pas par `Signale`, en contient un second, ou
    /// décide deux fois.
    pub fn replier<'a>(
        faits: impl IntoIterator<Item = &'a FaitConflit>,
    ) -> Result<Option<Self>, ErreurRepli> {
        let mut c: Option<Self> = None;
        for f in faits {
            c = Some(match (c, f) {
                (None, FaitConflit::Signale) => Self {
                    version: Version::INITIAL.next(),
                    etat: EtatConflit::EnAttenteDeDecision,
                },
                (None, FaitConflit::EscaladeDecidee) => {
                    return Err(ErreurRepli::PremierFaitAttendu);
                }
                (Some(_), FaitConflit::Signale) => return Err(ErreurRepli::SecondeOuverture),
                (Some(mut c), FaitConflit::EscaladeDecidee) => {
                    if c.etat == EtatConflit::Escalade {
                        return Err(ErreurRepli::DejaTranche);
                    }
                    c.etat = EtatConflit::Escalade;
                    c.version = c.version.next();
                    c
                }
            });
        }
        Ok(c)
    }

    /// Signaler un conflit (FR-013). Un signal est un fait OPCON ; il ne décide rien.
    ///
    /// # Errors
    /// Acteur non humain ; conflit déjà signalé sous cet identifiant.
    pub fn signaler(
        existant: Option<&Self>,
        nature: NatureActeur,
    ) -> Result<FaitConflit, ErreurDomaine> {
        exiger_personne(nature)?;
        if existant.is_some() {
            return Err(ErreurDomaine::ObjetExistant);
        }
        Ok(FaitConflit::Signale)
    }

    /// Décider l'escalade (FR-014, DoD-6) : seulement par une personne, seulement sur un conflit
    /// signalé et pas encore tranché.
    ///
    /// # Errors
    /// Acteur non humain ; conflit inconnu ; conflit déjà tranché.
    pub fn decider_escalade(
        existant: Option<&Self>,
        nature: NatureActeur,
    ) -> Result<FaitConflit, ErreurDomaine> {
        exiger_personne(nature)?;
        let c = existant.ok_or(ErreurDomaine::ObjetInconnu)?;
        if c.etat == EtatConflit::Escalade {
            return Err(ErreurDomaine::ObjetClos);
        }
        Ok(FaitConflit::EscaladeDecidee)
    }

    /// Vrai si le conflit a été escaladé par une décision humaine.
    #[must_use]
    pub fn est_escalade(&self) -> bool {
        self.etat == EtatConflit::Escalade
    }

    /// État du conflit.
    #[must_use]
    pub const fn etat(&self) -> EtatConflit {
        self.etat
    }

    /// Version courante.
    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signale() -> Conflit {
        Conflit::replier(&[FaitConflit::Signale]).unwrap().unwrap()
    }

    // @happy — signaler, puis décider : en attente, puis escaladé.
    #[test]
    fn signaler_puis_decider() {
        let f = Conflit::signaler(None, NatureActeur::Personne).unwrap();
        let c = Conflit::replier([&f]).unwrap().unwrap();
        assert_eq!(c.etat(), EtatConflit::EnAttenteDeDecision);
        assert!(!c.est_escalade());
        let d = Conflit::decider_escalade(Some(&c), NatureActeur::Personne).unwrap();
        let c = Conflit::replier([&f, &d]).unwrap().unwrap();
        assert_eq!(c.etat(), EtatConflit::Escalade);
        assert!(c.est_escalade());
        assert_eq!(c.version(), Version(2));
    }

    // @negative — décider sur un conflit inconnu ou déjà tranché.
    #[test]
    fn decider_sur_inconnu_ou_deja_tranche() {
        assert_eq!(
            Conflit::decider_escalade(None, NatureActeur::Personne),
            Err(ErreurDomaine::ObjetInconnu)
        );
        let c = Conflit::replier(&[FaitConflit::Signale, FaitConflit::EscaladeDecidee])
            .unwrap()
            .unwrap();
        assert_eq!(
            Conflit::decider_escalade(Some(&c), NatureActeur::Personne),
            Err(ErreurDomaine::ObjetClos)
        );
        assert_eq!(
            Conflit::signaler(Some(&signale()), NatureActeur::Personne),
            Err(ErreurDomaine::ObjetExistant)
        );
    }

    // @security — un agent ne signale ni ne décide (SEC-002, SEC-010).
    #[test]
    fn agent_refuse() {
        for n in [NatureActeur::Agent, NatureActeur::Service] {
            assert_eq!(
                Conflit::signaler(None, n),
                Err(ErreurDomaine::ActeurNonHumain)
            );
            assert_eq!(
                Conflit::decider_escalade(Some(&signale()), n),
                Err(ErreurDomaine::ActeurNonHumain)
            );
        }
    }

    // @security — un signal seul ne vaut jamais escalade (DoD 6).
    #[test]
    fn un_signal_seul_n_est_pas_une_escalade() {
        assert!(!signale().est_escalade());
    }

    // @negative — repli mal formé : décision sans signal, deux signaux, deux décisions.
    #[test]
    fn repli_mal_forme() {
        use FaitConflit::{EscaladeDecidee as D, Signale as S};
        assert_eq!(Conflit::replier([&D]), Err(ErreurRepli::PremierFaitAttendu));
        assert_eq!(
            Conflit::replier([&S, &S]),
            Err(ErreurRepli::SecondeOuverture)
        );
        assert_eq!(
            Conflit::replier([&S, &D, &D]),
            Err(ErreurRepli::DejaTranche)
        );
    }
}
