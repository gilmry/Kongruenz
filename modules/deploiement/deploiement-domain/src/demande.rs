//! Agrégat `Demande` : une demande de déploiement, reconstruite par repli de ses faits (ADR-011),
//! et ses fonctions de décision (ADR-019).
//!
//! Le demandeur et sa nature sont ceux de l'enveloppe du fait `Demandee`, jamais de sa charge :
//! le cas d'usage les lit dans l'audit au repli. Chaque décision passe par
//! [`crate::regles::juger`] (nature, puis situation), puis par les gardes de la ligne de l'acte.

use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur};
use kongruenz_kernel::event_store::Version;

use crate::cible::{Cible, MotifEchec, Revision, Substrat};
use crate::regles::{self, Acte, Effet, Garde, Situation};
use crate::{Decision, ErreurDomaine, ErreurRepli};

/// Un fait d'une demande, tel que le domaine le replie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaitDemande {
    /// La demande est ouverte par `demandeur`, de nature `nature`, pour `cible`.
    Demandee {
        demandeur: ActeurId,
        nature: NatureActeur,
        cible: Cible,
    },
    /// Une personne a consenti à `cible`.
    Autorisee {
        autorisateur: ActeurId,
        cible: Cible,
    },
    /// L'exécutant constate l'application de `revision` sur `substrat`.
    Appliquee {
        revision: Revision,
        substrat: Substrat,
    },
    /// L'exécutant constate l'échec, pour un motif fermé.
    Echouee {
        substrat: Substrat,
        motif: MotifEchec,
    },
}

impl FaitDemande {
    /// L'acte qui a produit ce fait.
    #[must_use]
    pub const fn acte(&self) -> Acte {
        match self {
            Self::Demandee { .. } => Acte::Demander,
            Self::Autorisee { .. } => Acte::Autoriser,
            Self::Appliquee { .. } => Acte::ConstaterApplication,
            Self::Echouee { .. } => Acte::ConstaterEchec,
        }
    }
}

/// État d'une demande.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EtatDemande {
    Demandee,
    Autorisee,
    Appliquee,
    Echouee,
}

/// Une demande, repliée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demande {
    version: Version,
    etat: EtatDemande,
    cible: Cible,
    demandeur: ActeurId,
    nature_demandeur: NatureActeur,
    /// Version du fait `Autorisee`, s'il y en a un.
    autorisee_en: Option<Version>,
}

impl Demande {
    /// Replie une suite de faits, dans l'ordre des versions. Aucun fait : aucune demande.
    ///
    /// # Errors
    /// [`ErreurRepli`] si la suite ne commence pas par `Demandee`, en contient une seconde, ou
    /// passe une transition que la table des actes n'enregistre pas.
    pub fn replier<'a>(
        faits: impl IntoIterator<Item = &'a FaitDemande>,
    ) -> Result<Option<Self>, ErreurRepli> {
        let mut d: Option<Self> = None;
        for f in faits {
            d = Some(match d {
                None => match f {
                    FaitDemande::Demandee {
                        demandeur,
                        nature,
                        cible,
                    } => Self {
                        version: Version::INITIAL.next(),
                        etat: EtatDemande::Demandee,
                        cible: cible.clone(),
                        demandeur: demandeur.clone(),
                        nature_demandeur: *nature,
                        autorisee_en: None,
                    },
                    _ => return Err(ErreurRepli::PremierFaitAttendu),
                },
                Some(mut d) => {
                    d.appliquer(f)?;
                    d
                }
            });
        }
        Ok(d)
    }

    /// Applique le fait suivant, si la table des actes l'enregistre dans la situation courante.
    ///
    /// # Errors
    /// [`ErreurRepli::SecondeOuverture`] pour un second `Demandee` ;
    /// [`ErreurRepli::TransitionInvalide`] pour un fait que la table n'enregistre pas ici, ou une
    /// autorisation d'une autre cible.
    pub fn appliquer(&mut self, f: &FaitDemande) -> Result<(), ErreurRepli> {
        if matches!(f, FaitDemande::Demandee { .. }) {
            return Err(ErreurRepli::SecondeOuverture);
        }
        if regles::effet(f.acte(), self.situation()) != Some(Effet::Enregistrer) {
            return Err(ErreurRepli::TransitionInvalide);
        }
        let version = self.version.next();
        self.etat = match f {
            FaitDemande::Autorisee { cible, .. } => {
                if *cible != self.cible {
                    return Err(ErreurRepli::TransitionInvalide);
                }
                self.autorisee_en = Some(version);
                EtatDemande::Autorisee
            }
            FaitDemande::Appliquee { .. } => EtatDemande::Appliquee,
            FaitDemande::Echouee { .. } => EtatDemande::Echouee,
            FaitDemande::Demandee { .. } => return Err(ErreurRepli::SecondeOuverture),
        };
        self.version = version;
        Ok(())
    }

    /// La situation de la demande pour la table des actes.
    #[must_use]
    pub const fn situation(&self) -> Situation {
        match self.etat {
            EtatDemande::Demandee => Situation::Demandee,
            EtatDemande::Autorisee => Situation::Autorisee,
            EtatDemande::Appliquee => Situation::Appliquee,
            EtatDemande::Echouee => Situation::Echouee,
        }
    }

    /// Juge un acte : la table (nature, puis situation), puis les gardes de sa ligne. Rend
    /// l'effet admis : enregistrer, ou rester sans effet.
    fn juger(
        existante: Option<&Self>,
        acte: Acte,
        nature: NatureActeur,
        garde: impl Fn(&Self, Garde) -> Result<(), ErreurDomaine>,
    ) -> Result<Effet, ErreurDomaine> {
        let situation = existante.map_or(Situation::Absente, Self::situation);
        let admis = regles::juger(acte, nature, situation)?;
        if let Some(d) = existante {
            for g in admis.gardes {
                garde(d, *g)?;
            }
        }
        Ok(admis.effet)
    }

    /// Les gardes, telles que la table les nomme.
    fn garder(
        &self,
        g: Garde,
        acteur: Option<&ActeurId>,
        cible: Option<&Cible>,
        constat: Option<(&Revision, Substrat)>,
    ) -> Result<(), ErreurDomaine> {
        match g {
            Garde::CibleIdentique => {
                if cible != Some(&self.cible) {
                    return Err(ErreurDomaine::CibleDifferente);
                }
            }
            Garde::AutreQueLeDemandeur => {
                if self.nature_demandeur == NatureActeur::Personne
                    && acteur == Some(&self.demandeur)
                {
                    return Err(ErreurDomaine::MemeDemandeur);
                }
            }
            Garde::RevisionEtSubstratAutorises => {
                if constat != Some((&self.cible.revision, self.cible.substrat)) {
                    return Err(ErreurDomaine::CibleDifferente);
                }
            }
        }
        Ok(())
    }

    /// Ouvrir une demande (ADR-019 § 1 et § 2) : d'un agent (une proposition) ou d'une personne ;
    /// jamais d'un service.
    ///
    /// # Errors
    /// Nature non admise ; demande déjà ouverte sous cet identifiant.
    pub fn demander(
        existante: Option<&Self>,
        demandeur: &ActeurId,
        nature: NatureActeur,
        cible: Cible,
    ) -> Result<FaitDemande, ErreurDomaine> {
        Self::juger(existante, Acte::Demander, nature, |d, g| {
            d.garder(g, Some(demandeur), Some(&cible), None)
        })?;
        Ok(FaitDemande::Demandee {
            demandeur: demandeur.clone(),
            nature,
            cible,
        })
    }

    /// Autoriser (ADR-019 § 2) : une personne seulement, sur la cible exacte de la demande, autre
    /// que la personne qui l'a déposée (ADR-010). Une seconde autorisation identique est sans
    /// effet.
    ///
    /// # Errors
    /// Nature non admise ; demande inconnue ou close ; cible différente ; même demandeur.
    pub fn autoriser(
        existante: Option<&Self>,
        autorisateur: &ActeurId,
        nature: NatureActeur,
        cible: Cible,
    ) -> Result<Decision<FaitDemande>, ErreurDomaine> {
        let effet = Self::juger(existante, Acte::Autoriser, nature, |d, g| {
            d.garder(g, Some(autorisateur), Some(&cible), None)
        })?;
        match (effet, existante.and_then(|d| d.autorisee_en)) {
            (Effet::SansEffet, Some(version)) => Ok(Decision::SansEffet { version }),
            _ => Ok(Decision::Fait(FaitDemande::Autorisee {
                autorisateur: autorisateur.clone(),
                cible,
            })),
        }
    }

    /// Constater l'application (ADR-019 § 3) : l'exécutant seulement, une fois, après
    /// l'autorisation, sur la révision et le substrat autorisés.
    ///
    /// # Errors
    /// Nature non admise ; demande inconnue, non autorisée ou close ; cible différente.
    pub fn constater_application(
        existante: Option<&Self>,
        nature: NatureActeur,
        revision: Revision,
        substrat: Substrat,
    ) -> Result<FaitDemande, ErreurDomaine> {
        Self::juger(existante, Acte::ConstaterApplication, nature, |d, g| {
            d.garder(g, None, None, Some((&revision, substrat)))
        })?;
        Ok(FaitDemande::Appliquee { revision, substrat })
    }

    /// Constater l'échec (ADR-019 § 3) : l'exécutant seulement, une fois, après l'autorisation,
    /// pour un motif de la liste fermée.
    ///
    /// # Errors
    /// Nature non admise ; demande inconnue, non autorisée ou close.
    pub fn constater_echec(
        existante: Option<&Self>,
        nature: NatureActeur,
        substrat: Substrat,
        motif: MotifEchec,
    ) -> Result<FaitDemande, ErreurDomaine> {
        Self::juger(existante, Acte::ConstaterEchec, nature, |d, g| {
            d.garder(g, None, None, None)
        })?;
        Ok(FaitDemande::Echouee { substrat, motif })
    }

    /// État de la demande.
    #[must_use]
    pub const fn etat(&self) -> EtatDemande {
        self.etat
    }

    /// Version courante (celle du dernier fait replié).
    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    /// La cible demandée.
    #[must_use]
    pub const fn cible(&self) -> &Cible {
        &self.cible
    }

    /// Qui a déposé la demande, et sa nature.
    #[must_use]
    pub const fn demandeur(&self) -> (&ActeurId, NatureActeur) {
        (&self.demandeur, self.nature_demandeur)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cible::{Application, Environnement};
    use NatureActeur::{Agent, Personne, Service};

    fn acteur(n: &str) -> ActeurId {
        ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap()
    }

    fn rev(c: char) -> Revision {
        Revision::try_from(c.to_string().repeat(40).as_str()).unwrap()
    }

    fn cible() -> Cible {
        Cible {
            application: Application::Taginy,
            revision: rev('a'),
            environnement: Environnement::Production,
            substrat: Substrat::PosteK3d,
        }
    }

    fn demandee_par(n: &str, nature: NatureActeur) -> FaitDemande {
        FaitDemande::Demandee {
            demandeur: acteur(n),
            nature,
            cible: cible(),
        }
    }

    fn autorisee() -> FaitDemande {
        FaitDemande::Autorisee {
            autorisateur: acteur("2"),
            cible: cible(),
        }
    }

    fn repliee(faits: &[FaitDemande]) -> Demande {
        Demande::replier(faits).unwrap().unwrap()
    }

    fn fait(d: Decision<FaitDemande>) -> FaitDemande {
        let Decision::Fait(f) = d else {
            unreachable!("acte sans effet")
        };
        f
    }

    // @happy — demande d'agent, autorisation d'une personne, application constatée.
    #[test]
    fn demande_d_agent_autorisee_puis_appliquee() {
        let f1 = Demande::demander(None, &acteur("agent"), Agent, cible()).unwrap();
        assert_eq!(f1, demandee_par("agent", Agent));
        let d = repliee(std::slice::from_ref(&f1));
        // Une demande d'agent est une proposition : elle reste `Demandee` (ADR-019 § 2).
        assert_eq!(d.etat(), EtatDemande::Demandee);
        assert_eq!(d.version(), Version(1));
        assert_eq!(d.demandeur(), (&acteur("agent"), Agent));
        let f2 = fait(Demande::autoriser(Some(&d), &acteur("1"), Personne, cible()).unwrap());
        let d = repliee(&[f1.clone(), f2.clone()]);
        assert_eq!(d.etat(), EtatDemande::Autorisee);
        let f3 = Demande::constater_application(Some(&d), Service, rev('a'), Substrat::PosteK3d)
            .unwrap();
        let d = repliee(&[f1, f2, f3]);
        assert_eq!(d.etat(), EtatDemande::Appliquee);
        assert_eq!(d.version(), Version(3));
        assert_eq!(d.cible(), &cible());
    }

    // @happy — échec constaté, pour chacun des six motifs.
    #[test]
    fn echec_constate_pour_chaque_motif() {
        let d = repliee(&[demandee_par("agent", Agent), autorisee()]);
        for motif in MotifEchec::TOUS {
            let f = Demande::constater_echec(Some(&d), Service, Substrat::VpsK3s, motif).unwrap();
            assert_eq!(
                f,
                FaitDemande::Echouee {
                    substrat: Substrat::VpsK3s,
                    motif
                }
            );
            let e = repliee(&[demandee_par("agent", Agent), autorisee(), f]);
            assert_eq!(e.etat(), EtatDemande::Echouee);
        }
    }

    // @happy — une personne peut aussi déposer la demande (attente-l2, L2-2).
    #[test]
    fn demande_d_une_personne_acceptee() {
        assert_eq!(
            Demande::demander(None, &acteur("1"), Personne, cible()),
            Ok(demandee_par("1", Personne))
        );
    }

    // @security — un service ne demande jamais (ADR-019 § 2, SEC-002).
    #[test]
    fn service_qui_demande_refuse() {
        assert_eq!(
            Demande::demander(None, &acteur("executant"), Service, cible()),
            Err(ErreurDomaine::NatureNonAdmise)
        );
    }

    // @security — un agent ou un service n'autorise jamais, même sur une demande ouverte, et le
    // refus de nature passe avant tout autre (SEC-002).
    #[test]
    fn agent_ou_service_qui_autorise_refuse() {
        let d = repliee(&[demandee_par("1", Personne)]);
        for n in [Agent, Service] {
            assert_eq!(
                Demande::autoriser(Some(&d), &acteur("agent"), n, cible()),
                Err(ErreurDomaine::NatureNonAdmise)
            );
            assert_eq!(
                Demande::autoriser(None, &acteur("agent"), n, cible()),
                Err(ErreurDomaine::NatureNonAdmise)
            );
        }
    }

    // @security — la cible consentie est celle de la demande, champ par champ (L1-3).
    #[test]
    fn autorisation_d_une_cible_differente_refusee() {
        let d = repliee(&[demandee_par("agent", Agent)]);
        let mut autres = Vec::new();
        let mut c = cible();
        c.application = Application::Carnet;
        autres.push(c);
        let mut c = cible();
        c.revision = rev('b');
        autres.push(c);
        let mut c = cible();
        c.environnement = Environnement::Dev;
        autres.push(c);
        let mut c = cible();
        c.substrat = Substrat::VpsK3s;
        autres.push(c);
        for c in autres {
            assert_eq!(
                Demande::autoriser(Some(&d), &acteur("1"), Personne, c.clone()),
                Err(ErreurDomaine::CibleDifferente),
                "{c:?}"
            );
        }
    }

    // @security — maker-checker (ADR-010) : la personne qui demande n'autorise pas elle-même ;
    // une autre personne, oui.
    #[test]
    fn meme_personne_qui_demande_et_autorise_refusee() {
        let d = repliee(&[demandee_par("1", Personne)]);
        assert_eq!(
            Demande::autoriser(Some(&d), &acteur("1"), Personne, cible()),
            Err(ErreurDomaine::MemeDemandeur)
        );
        assert!(matches!(
            Demande::autoriser(Some(&d), &acteur("2"), Personne, cible()),
            Ok(Decision::Fait(FaitDemande::Autorisee { .. }))
        ));
    }

    // @edge — une demande d'agent s'autorise par toute personne habilitée, même si son
    // identifiant d'acteur était celui de l'agent (natures différentes).
    #[test]
    fn demande_d_agent_autorisable_par_toute_personne() {
        let d = repliee(&[demandee_par("1", Agent)]);
        assert!(matches!(
            Demande::autoriser(Some(&d), &acteur("1"), Personne, cible()),
            Ok(Decision::Fait(_))
        ));
    }

    // @edge — une seconde autorisation identique est sans effet et rend la version de la
    // première ; différente, elle est refusée ; par le demandeur, refusée aussi.
    #[test]
    fn seconde_autorisation() {
        let d = repliee(&[demandee_par("1", Personne), autorisee()]);
        assert_eq!(
            Demande::autoriser(Some(&d), &acteur("3"), Personne, cible()),
            Ok(Decision::SansEffet {
                version: Version(2)
            })
        );
        let mut autre = cible();
        autre.environnement = Environnement::Staging;
        assert_eq!(
            Demande::autoriser(Some(&d), &acteur("3"), Personne, autre),
            Err(ErreurDomaine::CibleDifferente)
        );
        assert_eq!(
            Demande::autoriser(Some(&d), &acteur("1"), Personne, cible()),
            Err(ErreurDomaine::MemeDemandeur)
        );
    }

    // @negative — constat avant autorisation, sur une demande inconnue, ou d'un acteur qui n'est
    // pas un service.
    #[test]
    fn constat_avant_autorisation_ou_hors_nature_refuse() {
        let d = repliee(&[demandee_par("agent", Agent)]);
        assert_eq!(
            Demande::constater_application(Some(&d), Service, rev('a'), Substrat::PosteK3d),
            Err(ErreurDomaine::NonAutorisee)
        );
        assert_eq!(
            Demande::constater_echec(
                Some(&d),
                Service,
                Substrat::PosteK3d,
                MotifEchec::ChaineRompue
            ),
            Err(ErreurDomaine::NonAutorisee)
        );
        assert_eq!(
            Demande::constater_application(None, Service, rev('a'), Substrat::PosteK3d),
            Err(ErreurDomaine::ObjetInconnu)
        );
        let d = repliee(&[demandee_par("agent", Agent), autorisee()]);
        for n in [Agent, Personne] {
            assert_eq!(
                Demande::constater_application(Some(&d), n, rev('a'), Substrat::PosteK3d),
                Err(ErreurDomaine::NatureNonAdmise)
            );
            assert_eq!(
                Demande::constater_echec(Some(&d), n, Substrat::PosteK3d, MotifEchec::ChaineRompue),
                Err(ErreurDomaine::NatureNonAdmise)
            );
        }
    }

    // @negative — un second constat est refusé : l'état est final.
    #[test]
    fn double_constat_refuse() {
        let appliquee = FaitDemande::Appliquee {
            revision: rev('a'),
            substrat: Substrat::PosteK3d,
        };
        let echouee = FaitDemande::Echouee {
            substrat: Substrat::PosteK3d,
            motif: MotifEchec::ReconciliationEchouee,
        };
        for final_ in [appliquee, echouee] {
            let d = repliee(&[demandee_par("agent", Agent), autorisee(), final_]);
            assert_eq!(
                Demande::constater_application(Some(&d), Service, rev('a'), Substrat::PosteK3d),
                Err(ErreurDomaine::ObjetClos)
            );
            assert_eq!(
                Demande::constater_echec(
                    Some(&d),
                    Service,
                    Substrat::PosteK3d,
                    MotifEchec::ChaineRompue
                ),
                Err(ErreurDomaine::ObjetClos)
            );
            assert_eq!(
                Demande::autoriser(Some(&d), &acteur("3"), Personne, cible()),
                Err(ErreurDomaine::ObjetClos)
            );
        }
    }

    // @security — un constat d'application sur une autre révision ou un autre substrat que ceux
    // autorisés est refusé (ADR-019, précision 3 ; attente-l2, L2-4).
    #[test]
    fn constat_d_application_hors_cible_refuse() {
        let d = repliee(&[demandee_par("agent", Agent), autorisee()]);
        assert_eq!(
            Demande::constater_application(Some(&d), Service, rev('b'), Substrat::PosteK3d),
            Err(ErreurDomaine::CibleDifferente)
        );
        assert_eq!(
            Demande::constater_application(Some(&d), Service, rev('a'), Substrat::VpsK3s),
            Err(ErreurDomaine::CibleDifferente)
        );
    }

    // @negative — demande déjà ouverte ; autorisation d'une demande inconnue.
    #[test]
    fn demande_existante_ou_inconnue() {
        let d = repliee(&[demandee_par("agent", Agent)]);
        assert_eq!(
            Demande::demander(Some(&d), &acteur("agent"), Agent, cible()),
            Err(ErreurDomaine::ObjetExistant)
        );
        assert_eq!(
            Demande::autoriser(None, &acteur("1"), Personne, cible()),
            Err(ErreurDomaine::ObjetInconnu)
        );
    }

    // @negative — un repli mal formé est refusé : sans ouverture, deux ouvertures, constat sans
    // autorisation, deux autorisations, autorisation d'une autre cible, fait après l'état final.
    #[test]
    fn repli_mal_forme_refuse() {
        let ouverte = demandee_par("agent", Agent);
        let appliquee = FaitDemande::Appliquee {
            revision: rev('a'),
            substrat: Substrat::PosteK3d,
        };
        let mut autre = cible();
        autre.revision = rev('c');
        let autre_cible = FaitDemande::Autorisee {
            autorisateur: acteur("2"),
            cible: autre,
        };
        assert_eq!(
            Demande::replier(&[autorisee()]),
            Err(ErreurRepli::PremierFaitAttendu)
        );
        assert_eq!(
            Demande::replier(&[ouverte.clone(), ouverte.clone()]),
            Err(ErreurRepli::SecondeOuverture)
        );
        assert_eq!(
            Demande::replier(&[ouverte.clone(), appliquee.clone()]),
            Err(ErreurRepli::TransitionInvalide)
        );
        assert_eq!(
            Demande::replier(&[ouverte.clone(), autorisee(), autorisee()]),
            Err(ErreurRepli::TransitionInvalide)
        );
        assert_eq!(
            Demande::replier(&[ouverte.clone(), autre_cible]),
            Err(ErreurRepli::TransitionInvalide)
        );
        assert_eq!(
            Demande::replier(&[ouverte, autorisee(), appliquee.clone(), appliquee]),
            Err(ErreurRepli::TransitionInvalide)
        );
        assert_eq!(Demande::replier([]), Ok(None));
    }

    // @edge — chaque fait nomme l'acte qui l'a produit (lien avec la table).
    #[test]
    fn chaque_fait_nomme_son_acte() {
        assert_eq!(demandee_par("1", Personne).acte(), Acte::Demander);
        assert_eq!(autorisee().acte(), Acte::Autoriser);
    }
}
