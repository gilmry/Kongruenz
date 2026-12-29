//! Agrégat `Entite` : une entité, reconstruite par repli de ses faits (ADR-011, ADR-022).
//!
//! Ses fonctions de décision sont ici aussi : la table des actes, puis ses gardes. Qui consent est
//! l'acteur de l'enveloppe, jamais un champ de la charge : le cas d'usage le lit dans l'audit au
//! repli.

use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::ids::AggregateId;

use crate::constitution::{
    Constitution, EntiteId, Forme, MandatId, OrganeId, QualiteId, TypeOrgane,
};
use crate::decision::{
    Constat, DecisionId, DecisionOrgane, EtatDecision, Objet, Proposition, ResultatDecision, Titre,
    ValeurVoix, Voix,
};
use crate::regles::{self, Acte, Garde, Situation};
use crate::{Decision, ErreurDomaine, ErreurRepli};

/// Un fait d'une entité, tel que le domaine le replie. `entite_id` est celui de la charge du fait :
/// le repli le confronte à celui du flux (I-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaitEntite {
    /// La structure proposée.
    ConstitutionProposee {
        entite_id: EntiteId,
        constitution: Constitution,
    },
    /// Le consentement de `fondateur`, l'acteur de l'enveloppe.
    ConstitutionConsentie {
        entite_id: EntiteId,
        fondateur: ActeurId,
    },
    /// Une décision soumise à un organe.
    DecisionProposee {
        entite_id: EntiteId,
        proposition: Proposition,
    },
    /// Une voix, sous le titre qui la porte.
    VoixExprimee {
        entite_id: EntiteId,
        decision_id: DecisionId,
        titre: Titre,
        valeur: ValeurVoix,
    },
    /// Le résultat d'une décision, constaté sous un titre : il la clôt.
    ResultatConstate {
        entite_id: EntiteId,
        decision_id: DecisionId,
        titre: Titre,
        resultat: ResultatDecision,
    },
}

impl FaitEntite {
    /// L'entité que nomme la charge du fait.
    #[must_use]
    pub const fn entite_id(&self) -> EntiteId {
        match self {
            Self::ConstitutionProposee { entite_id, .. }
            | Self::ConstitutionConsentie { entite_id, .. }
            | Self::DecisionProposee { entite_id, .. }
            | Self::VoixExprimee { entite_id, .. }
            | Self::ResultatConstate { entite_id, .. } => *entite_id,
        }
    }
}

/// Situation d'une entité qui existe (l'absence n'en est pas une : aucune entité n'est rendue).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SituationEntite {
    EnConstitution,
    Constituee,
}

/// Un organe de l'entité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Organe {
    pub organe_id: OrganeId,
    pub type_organe: TypeOrgane,
}

/// Une qualité de membre, ouverte par le fait de version `ouverte_en`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualiteDeMembre {
    pub qualite_id: QualiteId,
    pub personne: ActeurId,
    pub ouverte_en: Version,
}

/// Un mandat dans un organe, ouvert par le fait de version `ouvert_en`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mandat {
    pub mandat_id: MandatId,
    pub organe_id: OrganeId,
    pub personne: ActeurId,
    pub ouvert_en: Version,
}

/// Version de la forme à la constitution (§ 2.2).
const PREMIERE_FORME: u64 = 1;

/// Une entité, repliée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entite {
    id: EntiteId,
    version: Version,
    situation: SituationEntite,
    /// La structure, telle que proposée.
    constitution: Constitution,
    organes: [Organe; 2],
    fondateurs: Vec<(ActeurId, bool)>,
    /// Qui a consenti, et la version du fait qui le porte.
    consentements: Vec<(ActeurId, Version)>,
    qualites: Vec<QualiteDeMembre>,
    mandats: Vec<Mandat>,
    decisions: Vec<DecisionOrgane>,
}

impl Entite {
    /// Replie les faits du flux de `entite_id`, dans l'ordre des versions. Aucun fait : aucune
    /// entité. La cohérence de la constitution se juge à la proposition, pas ici : un fait audité ne
    /// change pas de sens si cette règle change.
    ///
    /// # Errors
    /// [`ErreurRepli`] si la suite ne commence pas par une proposition, en contient une seconde,
    /// porte le consentement d'une personne qui n'avait pas à le donner, ou le fait d'une autre
    /// entité.
    pub fn replier<'a>(
        entite_id: EntiteId,
        faits: impl IntoIterator<Item = &'a FaitEntite>,
    ) -> Result<Option<Self>, ErreurRepli> {
        let mut entite: Option<Self> = None;
        for fait in faits {
            if fait.entite_id() != entite_id {
                return Err(ErreurRepli::AutreEntite);
            }
            match (fait, &mut entite) {
                (FaitEntite::ConstitutionProposee { constitution, .. }, None) => {
                    entite = Some(Self::proposee(entite_id, constitution));
                }
                (FaitEntite::ConstitutionProposee { .. }, Some(_)) => {
                    return Err(ErreurRepli::SecondeProposition);
                }
                (FaitEntite::ConstitutionConsentie { fondateur, .. }, Some(e)) => {
                    e.recevoir_consentement(fondateur)?;
                }
                (
                    FaitEntite::ConstitutionConsentie { .. }
                    | FaitEntite::DecisionProposee { .. }
                    | FaitEntite::VoixExprimee { .. }
                    | FaitEntite::ResultatConstate { .. },
                    None,
                ) => {
                    return Err(ErreurRepli::PremierFaitAttendu);
                }
                (FaitEntite::DecisionProposee { proposition, .. }, Some(e)) => {
                    e.recevoir_decision(proposition)?;
                }
                (
                    FaitEntite::VoixExprimee {
                        decision_id,
                        titre,
                        valeur,
                        ..
                    },
                    Some(e),
                ) => {
                    e.recevoir_voix(*decision_id, *titre, *valeur)?;
                }
                (
                    FaitEntite::ResultatConstate {
                        decision_id,
                        titre,
                        resultat,
                        ..
                    },
                    Some(e),
                ) => {
                    e.recevoir_constat(*decision_id, *titre, *resultat)?;
                }
            }
        }
        Ok(entite)
    }

    /// L'entité telle que proposée : ses deux organes, aucun consentement, rien d'ouvert.
    fn proposee(id: EntiteId, c: &Constitution) -> Self {
        Self {
            id,
            version: Version::INITIAL.next(),
            situation: SituationEntite::EnConstitution,
            constitution: c.clone(),
            organes: [
                Organe {
                    organe_id: c.assemblee_generale,
                    type_organe: TypeOrgane::AssembleeGenerale,
                },
                Organe {
                    organe_id: c.organe_administration,
                    type_organe: TypeOrgane::OrganeAdministration,
                },
            ],
            fondateurs: c.fondateurs.iter().map(|f| (f.clone(), false)).collect(),
            consentements: Vec::new(),
            qualites: Vec::new(),
            mandats: Vec::new(),
            decisions: Vec::new(),
        }
    }

    /// Applique un consentement : d'un fondateur cité, une fois. Au dernier, l'entité est constituée
    /// (I-3).
    fn recevoir_consentement(&mut self, fondateur: &ActeurId) -> Result<(), ErreurRepli> {
        let (_, consenti) = self
            .fondateurs
            .iter_mut()
            .find(|(f, consenti)| f == fondateur && !consenti)
            .ok_or(ErreurRepli::TransitionInvalide)?;
        *consenti = true;
        self.version = self.version.next();
        self.consentements.push((fondateur.clone(), self.version));
        if self.fondateurs.iter().all(|(_, consenti)| *consenti) {
            self.constituer();
        }
        Ok(())
    }

    /// Ouvre une qualité de membre par fondateur, dans leur ordre, et un mandat à l'organe
    /// d'administration par administrateur initial.
    fn constituer(&mut self) {
        let c = &self.constitution;
        self.situation = SituationEntite::Constituee;
        self.qualites = c
            .fondateurs
            .iter()
            .zip(&c.qualites)
            .map(|(personne, qualite_id)| QualiteDeMembre {
                qualite_id: *qualite_id,
                personne: personne.clone(),
                ouverte_en: self.version,
            })
            .collect();
        self.mandats = c
            .administrateurs_initiaux
            .iter()
            .map(|a| Mandat {
                mandat_id: a.mandat_id,
                organe_id: c.organe_administration,
                personne: a.personne.clone(),
                ouvert_en: self.version,
            })
            .collect();
    }

    /// La situation d'une entité pour la table des actes.
    fn situation_de(existante: Option<&Self>) -> Situation {
        existante.map_or(Situation::Absente, |e| match e.situation {
            SituationEntite::EnConstitution => Situation::EnConstitution,
            SituationEntite::Constituee => Situation::Constituee,
        })
    }

    /// Proposer une constitution. Le proposant ne consent pas par là : il consent, s'il est cité,
    /// par sa propre commande.
    ///
    /// # Errors
    /// Nature non admise ; entité déjà proposée ; constitution incohérente.
    pub fn proposer_constitution(
        existante: Option<&Self>,
        nature: NatureActeur,
        entite_id: EntiteId,
        constitution: Constitution,
    ) -> Result<FaitEntite, ErreurDomaine> {
        juger(
            Acte::ProposerConstitution,
            nature,
            Self::situation_de(existante),
            |g| match g {
                Garde::ConstitutionCoherente => constitution
                    .coherente(entite_id)
                    .then_some(())
                    .ok_or(ErreurDomaine::ConstitutionIncoherente),
                _ => Err(ErreurDomaine::SansTitre),
            },
        )?;
        Ok(FaitEntite::ConstitutionProposee {
            entite_id,
            constitution,
        })
    }

    /// Consentir à la constitution. Un second consentement du même fondateur est sans effet.
    ///
    /// # Errors
    /// Nature non admise ; entité inconnue ; acteur qui n'est pas un fondateur cité.
    pub fn consentir_constitution(
        existante: Option<&Self>,
        acteur: &ActeurId,
        nature: NatureActeur,
    ) -> Result<Decision<FaitEntite>, ErreurDomaine> {
        juger(
            Acte::ConsentirConstitution,
            nature,
            Self::situation_de(existante),
            |g| match g {
                Garde::FondateurCite => existante
                    .filter(|e| e.constitution.fondateurs.contains(acteur))
                    .map(|_| ())
                    .ok_or(ErreurDomaine::SansTitre),
                _ => Err(ErreurDomaine::ConstitutionIncoherente),
            },
        )?;
        let entite = existante.ok_or(ErreurDomaine::ObjetInconnu)?;
        let deja = entite.consentements.iter().find(|(f, _)| f == acteur);
        Ok(deja.map_or_else(
            || {
                Decision::Fait(FaitEntite::ConstitutionConsentie {
                    entite_id: entite.id,
                    fondateur: acteur.clone(),
                })
            },
            |(_, version)| Decision::SansEffet { version: *version },
        ))
    }

    /// Applique une proposition : une décision nouvelle, sans voix, dans une entité constituée.
    fn recevoir_decision(&mut self, p: &Proposition) -> Result<(), ErreurRepli> {
        if self.situation != SituationEntite::Constituee {
            return Err(ErreurRepli::TransitionInvalide);
        }
        if self
            .decisions
            .iter()
            .any(|d| d.decision_id == p.decision_id)
        {
            return Err(ErreurRepli::TransitionInvalide);
        }
        self.version = self.version.next();
        self.decisions.push(DecisionOrgane {
            decision_id: p.decision_id,
            organe_id: p.organe_id,
            objet: p.objet.clone(),
            corrige: p.corrige,
            etat: EtatDecision::Proposee,
            voix: Vec::new(),
        });
        Ok(())
    }

    /// Applique une voix : la première sous ce titre, sur une décision connue et non close.
    fn recevoir_voix(
        &mut self,
        decision_id: DecisionId,
        titre: Titre,
        valeur: ValeurVoix,
    ) -> Result<(), ErreurRepli> {
        let version = self.version.next();
        let d = self
            .decisions
            .iter_mut()
            .find(|d| d.decision_id == decision_id && d.etat == EtatDecision::Proposee)
            .ok_or(ErreurRepli::TransitionInvalide)?;
        if d.voix.iter().any(|v| v.titre == titre) {
            return Err(ErreurRepli::TransitionInvalide);
        }
        d.voix.push(Voix {
            titre,
            valeur,
            exprimee_en: version,
        });
        self.version = version;
        Ok(())
    }

    /// Applique un constat : il clôt une décision connue, une fois.
    fn recevoir_constat(
        &mut self,
        decision_id: DecisionId,
        titre: Titre,
        resultat: ResultatDecision,
    ) -> Result<(), ErreurRepli> {
        let version = self.version.next();
        let d = self
            .decisions
            .iter_mut()
            .find(|d| d.decision_id == decision_id && d.etat == EtatDecision::Proposee)
            .ok_or(ErreurRepli::TransitionInvalide)?;
        d.etat = EtatDecision::Close(Constat {
            resultat,
            titre,
            constate_en: version,
        });
        self.version = version;
        Ok(())
    }

    /// L'organe de cet identifiant dans l'entité.
    fn organe(&self, id: OrganeId) -> Result<&Organe, ErreurDomaine> {
        self.organes
            .iter()
            .find(|o| o.organe_id == id)
            .ok_or(ErreurDomaine::ObjetInconnu)
    }

    /// La décision de cet identifiant dans l'entité.
    fn decision(&self, id: DecisionId) -> Result<&DecisionOrgane, ErreurDomaine> {
        self.decisions
            .iter()
            .find(|d| d.decision_id == id)
            .ok_or(ErreurDomaine::ObjetInconnu)
    }

    /// Le titulaire d'un titre et l'organe où il donne voix.
    fn titulaire(&self, titre: Titre) -> Option<(&ActeurId, OrganeId)> {
        match titre {
            Titre::QualiteDeMembre(id) => self
                .qualites
                .iter()
                .find(|q| q.qualite_id == id)
                .map(|q| (&q.personne, self.constitution.assemblee_generale)),
            Titre::Mandat(id) => self
                .mandats
                .iter()
                .find(|m| m.mandat_id == id)
                .map(|m| (&m.personne, m.organe_id)),
        }
    }

    /// Le titre cité, s'il est ouvert et tenu par l'acteur : le seul endroit où les deux se comparent.
    fn tenu(&self, titre: Titre, acteur: &ActeurId) -> Option<(&ActeurId, OrganeId)> {
        self.titulaire(titre)
            .filter(|(personne, _)| *personne == acteur)
    }

    /// L'acteur tient le titre cité, quel que soit l'organe. Se juge avant tout autre défaut : qui n'a
    /// pas de titre n'apprend rien de l'entité (SEC-015).
    fn a_un_titre(&self, acteur: &ActeurId, titre: Titre) -> Result<(), ErreurDomaine> {
        self.tenu(titre, acteur)
            .map(|_| ())
            .ok_or(ErreurDomaine::SansTitre)
    }

    /// L'acteur tient le titre cité, et ce titre donne voix dans `organe_id` (I-9, R-10).
    fn juger_titre(
        &self,
        titre: Titre,
        acteur: &ActeurId,
        organe_id: OrganeId,
    ) -> Result<(), ErreurDomaine> {
        self.tenu(titre, acteur)
            .filter(|(_, organe)| *organe == organe_id)
            .map(|_| ())
            .ok_or(ErreurDomaine::SansTitre)
    }

    /// R-14 : un identifiant ne désigne qu'une chose, entité comprise.
    fn identifiants_distincts(&self, p: &Proposition) -> Result<(), ErreurDomaine> {
        let (entite, decision) = (self.id.as_uuid(), p.decision_id.as_uuid());
        let cree = match &p.objet {
            Objet::AdmettreMembre { qualite_id, .. } => Some(qualite_id.as_uuid()),
            Objet::OuvrirMandat { mandat_id, .. } => Some(mandat_id.as_uuid()),
            _ => None,
        };
        if decision == entite || cree.is_some_and(|c| c == entite || c == decision) {
            return Err(ErreurDomaine::ConstitutionIncoherente);
        }
        Ok(())
    }

    /// L'identifiant désigne déjà un objet de l'entité, de n'importe quel genre.
    fn pris<M>(&self, id: AggregateId<M>) -> bool {
        let id = id.as_uuid();
        self.organes.iter().any(|o| o.organe_id.as_uuid() == id)
            || self.qualites.iter().any(|q| q.qualite_id.as_uuid() == id)
            || self.mandats.iter().any(|m| m.mandat_id.as_uuid() == id)
            || self.decisions.iter().any(|d| d.decision_id.as_uuid() == id)
    }

    /// R-14 : l'identifiant proposé ne désigne encore rien dans l'entité.
    fn neuf<M>(&self, id: AggregateId<M>) -> Result<(), ErreurDomaine> {
        if self.pris(id) {
            return Err(ErreurDomaine::ObjetExistant);
        }
        Ok(())
    }

    /// La décision, si elle est adoptée, peut s'exécuter : identifiants neufs, objets connus, titre pas
    /// déjà ouvert, organe qui porte des mandats (R-13 à R-15, R-17 à R-19).
    fn executable(&self, p: &Proposition) -> Result<(), ErreurDomaine> {
        self.identifiants_distincts(p)?;
        self.neuf(p.decision_id)?;
        if let Some(c) = p.corrige {
            self.decision(c)?;
        }
        match &p.objet {
            Objet::AdmettreMembre {
                personne,
                qualite_id,
            } => {
                self.neuf(*qualite_id)?;
                if self.qualites.iter().any(|q| q.personne == *personne) {
                    return Err(ErreurDomaine::TitreDejaOuvert);
                }
            }
            Objet::RetirerMembre { qualite_id } => {
                if !self.qualites.iter().any(|q| q.qualite_id == *qualite_id) {
                    return Err(ErreurDomaine::ObjetInconnu);
                }
            }
            Objet::OuvrirMandat {
                organe_id,
                personne,
                mandat_id,
            } => {
                if self.organe(*organe_id)?.type_organe != TypeOrgane::OrganeAdministration {
                    return Err(ErreurDomaine::OrganeInadmis);
                }
                self.neuf(*mandat_id)?;
                if self
                    .mandats
                    .iter()
                    .any(|m| m.personne == *personne && m.organe_id == *organe_id)
                {
                    return Err(ErreurDomaine::TitreDejaOuvert);
                }
            }
            Objet::CloreMandat { mandat_id } => {
                if !self.mandats.iter().any(|m| m.mandat_id == *mandat_id) {
                    return Err(ErreurDomaine::ObjetInconnu);
                }
            }
            Objet::DurcirPlafond { organe_id, .. } => {
                self.organe(*organe_id)?;
            }
            Objet::ReecrireForme { .. } | Objet::Reference => {}
        }
        Ok(())
    }

    /// Proposer une décision à un organe, sous un titre qui y donne voix. Le titre se juge avant tout
    /// autre défaut.
    ///
    /// # Errors
    /// Nature non admise ; entité inconnue ; acteur sans titre, dans l'entité ou dans cet organe ;
    /// organe, objet ou décision corrigée inconnus ; identifiant déjà pris ou répété ; titre déjà
    /// ouvert ; organe sans mandat.
    pub fn proposer_decision(
        existante: Option<&Self>,
        acteur: &ActeurId,
        nature: NatureActeur,
        proposition: &Proposition,
    ) -> Result<FaitEntite, ErreurDomaine> {
        let connue = || existante.ok_or(ErreurDomaine::ObjetInconnu);
        juger(
            Acte::ProposerDecision,
            nature,
            Self::situation_de(existante),
            |g| match g {
                Garde::OrganeConnu => {
                    let e = connue()?;
                    e.a_un_titre(acteur, proposition.titre)?;
                    e.organe(proposition.organe_id).map(|_| ())
                }
                Garde::TitreDansLOrgane => {
                    connue()?.juger_titre(proposition.titre, acteur, proposition.organe_id)
                }
                Garde::Executable => connue()?.executable(proposition),
                _ => Err(ErreurDomaine::SansTitre),
            },
        )?;
        Ok(FaitEntite::DecisionProposee {
            entite_id: connue()?.id,
            proposition: proposition.clone(),
        })
    }

    /// Juge, par la table, un acte sur une décision de l'entité (voter, constater). Le
    /// titre se juge avant tout autre défaut, clôture comprise (SEC-015).
    fn juger_sur_decision(
        acte: Acte,
        existante: Option<&Self>,
        acteur: &ActeurId,
        nature: NatureActeur,
        decision_id: DecisionId,
        titre: Titre,
    ) -> Result<(), ErreurDomaine> {
        let connue = || existante.ok_or(ErreurDomaine::ObjetInconnu);
        juger(acte, nature, Self::situation_de(existante), |g| match g {
            Garde::DecisionConnue => {
                let e = connue()?;
                e.a_un_titre(acteur, titre)?;
                e.decision(decision_id).map(|_| ())
            }
            Garde::TitreDansLOrgane => {
                let e = connue()?;
                e.juger_titre(titre, acteur, e.decision(decision_id)?.organe_id)
            }
            Garde::DecisionOuverte => match connue()?.decision(decision_id)?.etat {
                EtatDecision::Proposee => Ok(()),
                EtatDecision::Close(_) => Err(ErreurDomaine::ObjetClos),
            },
            _ => Err(ErreurDomaine::SansTitre),
        })
    }

    /// Exprimer une voix sous un titre. La première est définitive ; la même valeur renvoyée est sans
    /// effet.
    ///
    /// # Errors
    /// Nature non admise ; entité ou décision inconnues ; acteur sans titre dans l'organe de la
    /// décision ; décision close ; voix différente déjà exprimée sous ce titre.
    pub fn voter(
        existante: Option<&Self>,
        acteur: &ActeurId,
        nature: NatureActeur,
        decision_id: DecisionId,
        titre: Titre,
        valeur: ValeurVoix,
    ) -> Result<Decision<FaitEntite>, ErreurDomaine> {
        let connue = || existante.ok_or(ErreurDomaine::ObjetInconnu);
        Self::juger_sur_decision(Acte::Voter, existante, acteur, nature, decision_id, titre)?;
        let d = connue()?.decision(decision_id)?;
        match d.voix.iter().find(|v| v.titre == titre) {
            None => Ok(Decision::Fait(FaitEntite::VoixExprimee {
                entite_id: connue()?.id,
                decision_id,
                titre,
                valeur,
            })),
            Some(v) if v.valeur == valeur => Ok(Decision::SansEffet {
                version: v.exprimee_en,
            }),
            Some(_) => Err(ErreurDomaine::VoixDejaExprimee),
        }
    }

    /// Constater le résultat d'une décision sous un titre qui donne voix dans son organe : elle se clôt.
    /// Le résultat est celui que l'acteur constate, jamais comparé aux voix (I-12). Un second constat est
    /// refusé, même identique.
    ///
    /// # Errors
    /// Nature non admise ; entité ou décision inconnues ; acteur sans titre dans l'organe de la
    /// décision ; décision close.
    pub fn constater_resultat(
        existante: Option<&Self>,
        acteur: &ActeurId,
        nature: NatureActeur,
        decision_id: DecisionId,
        titre: Titre,
        resultat: ResultatDecision,
    ) -> Result<FaitEntite, ErreurDomaine> {
        let connue = || existante.ok_or(ErreurDomaine::ObjetInconnu);
        Self::juger_sur_decision(
            Acte::ConstaterResultat,
            existante,
            acteur,
            nature,
            decision_id,
            titre,
        )?;
        Ok(FaitEntite::ResultatConstate {
            entite_id: connue()?.id,
            decision_id,
            titre,
            resultat,
        })
    }

    #[must_use]
    pub const fn entite_id(&self) -> EntiteId {
        self.id
    }

    /// Version courante (celle du dernier fait replié).
    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    pub const fn situation(&self) -> SituationEntite {
        self.situation
    }

    /// Forme courante et sa version (1 à la constitution).
    #[must_use]
    pub const fn forme(&self) -> (Forme, u64) {
        (self.constitution.forme, PREMIERE_FORME)
    }

    /// Plafond de l'entité, relu par le cas d'usage pour `Plafonds.entite` (FR-E20).
    #[must_use]
    pub const fn plafond(&self) -> Niveau {
        self.constitution.plafond
    }

    #[must_use]
    pub const fn organes(&self) -> &[Organe] {
        &self.organes
    }

    #[must_use]
    pub const fn organe_designe(&self) -> TypeOrgane {
        self.constitution.organe_designe
    }

    /// Les fondateurs cités, dans l'ordre de la proposition ; vrai si le fondateur a consenti.
    #[must_use]
    pub fn fondateurs(&self) -> &[(ActeurId, bool)] {
        &self.fondateurs
    }

    #[must_use]
    pub fn qualites(&self) -> &[QualiteDeMembre] {
        &self.qualites
    }

    #[must_use]
    pub fn mandats(&self) -> &[Mandat] {
        &self.mandats
    }

    /// Les décisions soumises aux organes, dans l'ordre de leur proposition.
    #[must_use]
    pub fn decisions(&self) -> &[DecisionOrgane] {
        &self.decisions
    }
}

/// Juge un acte : la table (nature, puis situation), puis chaque garde de sa ligne.
fn juger(
    acte: Acte,
    nature: NatureActeur,
    situation: Situation,
    garde: impl Fn(&Garde) -> Result<(), ErreurDomaine>,
) -> Result<(), ErreurDomaine> {
    regles::juger(acte, nature, situation)?
        .iter()
        .try_for_each(garde)
}
