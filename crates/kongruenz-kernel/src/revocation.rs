//! Révocation des habilitations par déconnexion (ADR-012 amendé, FR-006, story 1.10).
//!
//! Keycloak notifie la fin d'une session par la déconnexion back-channel d'`OpenID Connect` : un
//! `logout_token` signé, reçu sur `POST /v1/revocations`, qui désigne une session (`sid`), un
//! sujet (`sub`) ou les deux. L'adaptateur le vérifie comme un jeton ([`VerificateurDeconnexion`])
//! et en tire une [`Deconnexion`] ; [`recevoir_deconnexion`] l'inscrit au port [`Revocations`].
//! Le gestionnaire interroge ce port après la revérification de l'habilitation
//! ([`crate::habilitation::relire_et_verifier_revocations`]).
//!
//! Règle ([`revoque_par`]) :
//! - **session** désignée : toute habilitation de cette session est révoquée (une session fermée
//!   n'émet plus de jeton) ; si le sujet est aussi désigné, il doit concorder ;
//! - **sujet seul** : les habilitations de ce sujet **émises jusqu'à** la déconnexion
//!   (`emis_le <= avant`, à la seconde près) sont révoquées ; un jeton émis après est accepté.
//!
//! `avant` est l'émission du `logout_token` (`iat`), non l'heure de réception : un retard de
//! livraison ne révoque pas un jeton émis entre-temps par une nouvelle connexion. Une révocation se
//! garde jusqu'à l'expiration maximale des jetons, puis se purge : au-delà, tout jeton qu'elle
//! visait a expiré.

use async_trait::async_trait;
use thiserror::Error;

use crate::enveloppe::{ActeurId, SessionId};
use crate::habilitation::{ErreurJeton, Habilitation};
use crate::time::OccurredAt;

/// Une déconnexion vérifiée : une session, un sujet, ou les deux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deconnexion {
    sujet: Option<ActeurId>,
    session: Option<SessionId>,
    avant: OccurredAt,
}

/// Une déconnexion doit désigner au moins un sujet ou une session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[error("déconnexion sans sujet ni session")]
pub struct DeconnexionVide;

impl Deconnexion {
    /// # Errors
    /// [`DeconnexionVide`] si ni le sujet ni la session ne sont donnés.
    pub fn new(
        sujet: Option<ActeurId>,
        session: Option<SessionId>,
        avant: OccurredAt,
    ) -> Result<Self, DeconnexionVide> {
        if sujet.is_none() && session.is_none() {
            return Err(DeconnexionVide);
        }
        Ok(Self {
            sujet,
            session,
            avant,
        })
    }

    #[must_use]
    pub const fn sujet(&self) -> Option<&ActeurId> {
        self.sujet.as_ref()
    }

    #[must_use]
    pub const fn session(&self) -> Option<&SessionId> {
        self.session.as_ref()
    }

    /// Émission du `logout_token` : la borne des jetons révoqués d'un sujet.
    #[must_use]
    pub const fn avant(&self) -> OccurredAt {
        self.avant
    }
}

/// Vrai si `deconnexion` révoque `habilitation`.
#[must_use]
pub fn revoque_par(deconnexion: &Deconnexion, habilitation: &Habilitation) -> bool {
    let sujet_concorde = |s: &ActeurId| *s == habilitation.sujet;
    deconnexion.session.as_ref().map_or_else(
        // Sujet seul : les jetons émis jusqu'à la déconnexion.
        || {
            deconnexion.sujet.as_ref().is_some_and(sujet_concorde)
                && habilitation.emis_le.0 <= deconnexion.avant.0
        },
        // Session : toute habilitation de la session, sujet concordant s'il est donné.
        |sid| {
            habilitation.session.as_ref() == Some(sid)
                && deconnexion.sujet.as_ref().is_none_or(sujet_concorde)
        },
    )
}

/// Le registre des révocations ne répond pas : ce n'est pas un refus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurRevocation {
    #[error("registre des révocations indisponible")]
    Indisponible,
}

/// Port `Revocations` (architecture § 3) : en mémoire pour la tranche.
///
/// Écart avec la table de l'architecture (`revoquer(sujet, session, avant)`,
/// `est_revoque(habilitation) -> bool`) : les trois arguments voyagent dans une [`Deconnexion`]
/// qui refuse le cas vide, et les deux méthodes peuvent répondre « indisponible ».
#[async_trait]
pub trait Revocations: Send + Sync {
    /// Inscrit une déconnexion.
    async fn revoquer(&self, deconnexion: Deconnexion) -> Result<(), ErreurRevocation>;

    /// Vrai si une déconnexion inscrite révoque `habilitation`.
    async fn est_revoque(&self, habilitation: &Habilitation) -> Result<bool, ErreurRevocation>;
}

/// Port `VerificateurDeconnexion` : vérifie un `logout_token` brut. Adaptateur : Keycloak
/// (story 1.10) ; fictif pour les tests.
#[async_trait]
pub trait VerificateurDeconnexion: Send + Sync {
    /// # Errors
    /// Une variante de [`ErreurJeton`] par refus, ou [`ErreurJeton::Indisponible`].
    async fn verifier_deconnexion(&self, logout_token: &str) -> Result<Deconnexion, ErreurJeton>;
}

/// Vérifie un `logout_token` puis inscrit la déconnexion : ce que fait `POST /v1/revocations`.
/// Un jeton refusé ne révoque rien.
///
/// # Errors
/// Le refus du vérificateur (réponse 400) ; [`ErreurJeton::Indisponible`] si le vérificateur ou
/// le registre ne répond pas.
pub async fn recevoir_deconnexion(
    verificateur: &dyn VerificateurDeconnexion,
    revocations: &dyn Revocations,
    logout_token: &str,
) -> Result<(), ErreurJeton> {
    let d = verificateur.verifier_deconnexion(logout_token).await?;
    revocations
        .revoquer(d)
        .await
        .map_err(|ErreurRevocation::Indisponible| ErreurJeton::Indisponible)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::{Duration, TimeZone, Utc};
    use proptest::prelude::*;

    use super::*;
    use crate::enveloppe::{NatureActeur, Role};
    use crate::habilitation::{Niveau, Portee};

    fn t(s: i64) -> OccurredAt {
        OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap() + Duration::seconds(s))
    }

    fn sujet(s: &str) -> ActeurId {
        ActeurId::try_from(s).unwrap()
    }

    fn session(s: &str) -> SessionId {
        SessionId::try_from(s).unwrap()
    }

    /// Habilitation de `sujet-fictif-1`, session `sid-fictif-1`, émise à `t(emis)`.
    fn hab(emis: i64) -> Habilitation {
        Habilitation {
            sujet: sujet("sujet-fictif-1"),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: [Portee::try_from("associe.rfc.consentir").unwrap()].into(),
            niveau: Niveau(2),
            expire_le: t(emis + 300),
            emis_le: t(emis),
            session: Some(session("sid-fictif-1")),
        }
    }

    fn par_session(sid: &str, avant: i64) -> Deconnexion {
        Deconnexion::new(None, Some(session(sid)), t(avant)).unwrap()
    }

    fn par_sujet(sub: &str, avant: i64) -> Deconnexion {
        Deconnexion::new(Some(sujet(sub)), None, t(avant)).unwrap()
    }

    // @happy — une déconnexion de session révoque les habilitations de cette session.
    #[test]
    fn session_revoquee() {
        assert!(revoque_par(&par_session("sid-fictif-1", 10), &hab(0)));
        let les_deux = Deconnexion::new(
            Some(sujet("sujet-fictif-1")),
            Some(session("sid-fictif-1")),
            t(10),
        )
        .unwrap();
        assert!(revoque_par(&les_deux, &hab(0)));
    }

    // @negative — autre session, autre sujet, ou session sans sujet concordant : rien n'est
    // révoqué ; une habilitation sans session n'est pas visée par une déconnexion de session.
    #[test]
    fn rien_hors_de_la_designation() {
        assert!(!revoque_par(&par_session("sid-fictif-2", 10), &hab(0)));
        assert!(!revoque_par(&par_sujet("sujet-fictif-2", 10), &hab(0)));
        let discordante = Deconnexion::new(
            Some(sujet("sujet-fictif-2")),
            Some(session("sid-fictif-1")),
            t(10),
        )
        .unwrap();
        assert!(!revoque_par(&discordante, &hab(0)));
        let sans_session = Habilitation {
            session: None,
            ..hab(0)
        };
        assert!(!revoque_par(
            &par_session("sid-fictif-1", 10),
            &sans_session
        ));
    }

    // @edge — sujet seul : émis avant ou à la même seconde, révoqué ; émis après, accepté.
    #[test]
    fn sujet_borne_a_la_seconde() {
        let d = par_sujet("sujet-fictif-1", 10);
        assert!(revoque_par(&d, &hab(9)));
        assert!(revoque_par(&d, &hab(10)));
        assert!(!revoque_par(&d, &hab(11)));
        // Une nouvelle session du même sujet, ouverte après la déconnexion, n'est pas visée.
        let nouvelle = Habilitation {
            session: Some(session("sid-fictif-2")),
            ..hab(11)
        };
        assert!(!revoque_par(&d, &nouvelle));
    }

    // @negative — une déconnexion ne désigne jamais « tout le monde ».
    #[test]
    fn deconnexion_vide_refusee() {
        assert_eq!(Deconnexion::new(None, None, t(0)), Err(DeconnexionVide));
        assert!(SessionId::try_from("sid avec espace").is_err());
    }

    proptest! {
        // @edge — propriété : par sujet seul, révoqué si et seulement si émis au plus tard à
        // `avant`.
        #[test]
        fn sujet_seul_selon_l_emission(emis in -600i64..600, avant in -600i64..600) {
            prop_assert_eq!(revoque_par(&par_sujet("sujet-fictif-1", avant), &hab(emis)), emis <= avant);
        }
    }

    #[derive(Default)]
    struct RegistreEssai(Mutex<Vec<Deconnexion>>);

    #[async_trait]
    impl Revocations for RegistreEssai {
        async fn revoquer(&self, d: Deconnexion) -> Result<(), ErreurRevocation> {
            self.0.lock().unwrap().push(d);
            Ok(())
        }
        async fn est_revoque(&self, h: &Habilitation) -> Result<bool, ErreurRevocation> {
            Ok(self.0.lock().unwrap().iter().any(|d| revoque_par(d, h)))
        }
    }

    struct EnPanne;

    #[async_trait]
    impl Revocations for EnPanne {
        async fn revoquer(&self, _: Deconnexion) -> Result<(), ErreurRevocation> {
            Err(ErreurRevocation::Indisponible)
        }
        async fn est_revoque(&self, _: &Habilitation) -> Result<bool, ErreurRevocation> {
            Err(ErreurRevocation::Indisponible)
        }
    }

    struct Verificateur;

    #[async_trait]
    impl VerificateurDeconnexion for Verificateur {
        async fn verifier_deconnexion(&self, brut: &str) -> Result<Deconnexion, ErreurJeton> {
            match brut {
                "valide" => Ok(par_session("sid-fictif-1", 10)),
                "expire" => Err(ErreurJeton::Expire),
                "panne" => Err(ErreurJeton::Indisponible),
                _ => Err(ErreurJeton::Invalide),
            }
        }
    }

    // @happy @negative @security — un `logout_token` vérifié est inscrit ; un refus (fausse
    // déconnexion, expirée) n'inscrit rien ; la panne du registre n'est pas un refus.
    #[tokio::test]
    async fn reception_d_une_deconnexion() {
        let r = RegistreEssai::default();
        for (brut, attendu) in [
            ("faux", ErreurJeton::Invalide),
            ("expire", ErreurJeton::Expire),
            ("panne", ErreurJeton::Indisponible),
        ] {
            assert_eq!(
                recevoir_deconnexion(&Verificateur, &r, brut).await,
                Err(attendu)
            );
        }
        assert_eq!(r.est_revoque(&hab(0)).await, Ok(false));
        assert_eq!(
            recevoir_deconnexion(&Verificateur, &r, "valide").await,
            Ok(())
        );
        assert_eq!(r.est_revoque(&hab(0)).await, Ok(true));
        assert_eq!(
            recevoir_deconnexion(&Verificateur, &EnPanne, "valide").await,
            Err(ErreurJeton::Indisponible)
        );
    }
}
