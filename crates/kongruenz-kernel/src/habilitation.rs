//! Habilitations relues par `jti` et plafond le plus strict (ADR-012 ; FR-006, story 1.6).
//!
//! L'enveloppe ne transporte que `jeton_id`. L'adaptateur HTTP, après avoir vérifié le jeton,
//! dépose une [`Habilitation`] sous ce `jti` dans le port [`Habilitations`] ; le gestionnaire la
//! relit et la **revérifie au moment du traitement** par [`verifier_habilitation`]. Une
//! habilitation absente vaut refus.
//!
//! Plafond : les niveaux forment un ordre total ([`Niveau`]) ; le niveau effectif est le plus
//! strict du niveau porté par l'habilitation, du plafond du rôle et du plafond de l'entité
//! ([`plafond`]). Les valeurs des niveaux et le nom du claim qui les porte (`acr`) relèvent de la
//! configuration du royaume `[hypothèse à valider, ADR-012 § 5]`.

use std::collections::BTreeSet;

use async_trait::async_trait;
use thiserror::Error;

use crate::enveloppe::{
    ActeurId, Enveloppe, ErreurForme, JetonId, NatureActeur, Role, SessionId, texte_contraint,
};
use crate::revocation::{ErreurRevocation, Revocations};
use crate::time::OccurredAt;

fn forme_portee(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|p| p.is_ascii_lowercase())
        && s.len() <= 64
        && s.chars().all(|x| {
            x.is_ascii_lowercase() || x.is_ascii_digit() || matches!(x, '_' | '.' | ':' | '-')
        })
}

texte_contraint!(
    /// Une portée (`scope`) accordée par le jeton, ex. `associe.rfc.consentir`.
    Portee,
    forme_portee,
    ErreurForme::Portee
);

/// Niveau d'assurance, sur un ordre total : plus grand = plus fort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Niveau(pub u8);

/// Le plus strict de deux plafonds.
#[must_use]
pub fn plafond(a: Niveau, b: Niveau) -> Niveau {
    a.min(b)
}

/// Droits déposés sous un `jti` après vérification du jeton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Habilitation {
    pub sujet: ActeurId,
    pub nature_acteur: NatureActeur,
    pub role: Role,
    pub portees: BTreeSet<Portee>,
    pub niveau: Niveau,
    pub expire_le: OccurredAt,
    /// Émission du jeton (`iat`) : une révocation du sujet vaut pour les jetons émis jusqu'à elle.
    pub emis_le: OccurredAt,
    /// Session du fournisseur d'identité (`sid`), si le jeton en porte une.
    pub session: Option<SessionId>,
}

/// Ce qu'une commande exige.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exigence {
    pub portee: Portee,
    pub niveau_requis: Niveau,
    /// Proposer, Consentir, Objecter, Signaler, `DeciderEscalade` : une personne seulement.
    pub personne_seulement: bool,
}

/// Plafonds applicables au traitement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plafonds {
    pub role: Niveau,
    pub entite: Niveau,
}

/// Refus d'habilitation. Ne porte jamais le jeton ni ses claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurHabilitation {
    #[error("aucune habilitation sous cet identifiant de jeton")]
    Absente,
    #[error("habilitation expirée au traitement")]
    Expiree,
    #[error("habilitation hors portée")]
    HorsPortee,
    #[error("niveau insuffisant")]
    NiveauInsuffisant,
    #[error("commande réservée à une personne")]
    ActeurNonHumain,
    #[error("l'enveloppe ne correspond pas à l'habilitation")]
    Discordante,
    /// Sujet ou session révoqué par une déconnexion (story 1.10).
    #[error("habilitation révoquée")]
    Revoquee,
    #[error("registre d'habilitations indisponible")]
    Indisponible,
}

/// Revérifie une habilitation au moment du traitement.
///
/// # Errors
/// Une variante de [`ErreurHabilitation`] par refus.
pub fn verifier_habilitation(
    habilitation: Option<&Habilitation>,
    enveloppe: &Enveloppe,
    exigence: &Exigence,
    plafonds: Plafonds,
    maintenant: OccurredAt,
) -> Result<(), ErreurHabilitation> {
    let h = habilitation.ok_or(ErreurHabilitation::Absente)?;
    if maintenant.0 >= h.expire_le.0 {
        return Err(ErreurHabilitation::Expiree);
    }
    if h.sujet != *enveloppe.acteur()
        || h.role != *enveloppe.role()
        || h.nature_acteur != enveloppe.nature_acteur()
    {
        return Err(ErreurHabilitation::Discordante);
    }
    if exigence.personne_seulement && h.nature_acteur != NatureActeur::Personne {
        return Err(ErreurHabilitation::ActeurNonHumain);
    }
    if !h.portees.contains(&exigence.portee) {
        return Err(ErreurHabilitation::HorsPortee);
    }
    let effectif = plafond(h.niveau, plafond(plafonds.role, plafonds.entite));
    if effectif < exigence.niveau_requis {
        return Err(ErreurHabilitation::NiveauInsuffisant);
    }
    Ok(())
}

/// Port `Habilitations` (ADR-012) : en mémoire pour la tranche, bornée par `exp`.
#[async_trait]
pub trait Habilitations: Send + Sync {
    /// Dépose l'habilitation d'un jeton vérifié.
    async fn deposer(
        &self,
        jti: JetonId,
        habilitation: Habilitation,
    ) -> Result<(), ErreurHabilitation>;

    /// Relit l'habilitation d'un `jti`.
    async fn lire(&self, jti: &JetonId) -> Result<Option<Habilitation>, ErreurHabilitation>;
}

/// Refus d'un jeton d'accès à la frontière. Ne porte jamais le jeton ni ses claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurJeton {
    /// Signature, algorithme, émetteur, audience, forme ou claims obligatoires refusés.
    #[error("jeton invalide")]
    Invalide,
    /// Hors de sa fenêtre de validité (`exp`, `nbf`), tolérance comprise.
    #[error("jeton expiré")]
    Expire,
    /// Émis avant une révocation de son sujet ou de sa session (story 1.10).
    #[error("jeton révoqué")]
    Revoque,
    /// Les clés de l'émetteur ou le registre ne répondent pas : ce n'est pas un refus.
    #[error("vérification du jeton indisponible")]
    Indisponible,
}

/// Un jeton vérifié : son identifiant (`jti`) et les droits qu'il porte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JetonVerifie {
    pub jti: JetonId,
    pub habilitation: Habilitation,
}

/// Port `VerificateurJeton` (architecture § 3, ADR-012) : vérifie un jeton d'accès brut.
///
/// Il en tire l'habilitation. Adaptateurs : Keycloak et son JWKS (story 1.8), fictif pour les
/// tests. Écart avec la table de l'architecture (`-> Habilitation`) : le `jti` est rendu avec, pour le
/// dépôt (A-12).
#[async_trait]
pub trait VerificateurJeton: Send + Sync {
    /// Vérifie `jeton_brut`.
    ///
    /// # Errors
    /// Une variante de [`ErreurJeton`] par refus, ou [`ErreurJeton::Indisponible`].
    async fn verifier(&self, jeton_brut: &str) -> Result<JetonVerifie, ErreurJeton>;
}

/// Vérifie un jeton puis dépose son habilitation sous son `jti` : ce que fait l'adaptateur HTTP
/// avant de compléter l'enveloppe. Rend le `jti`, seul transporté par l'enveloppe.
///
/// # Errors
/// Le refus du vérificateur ; [`ErreurJeton::Invalide`] si le `jti` porte déjà d'autres droits ;
/// [`ErreurJeton::Indisponible`] si le registre ne répond pas.
pub async fn verifier_et_deposer(
    verificateur: &dyn VerificateurJeton,
    registre: &dyn Habilitations,
    jeton_brut: &str,
) -> Result<JetonId, ErreurJeton> {
    let JetonVerifie { jti, habilitation } = verificateur.verifier(jeton_brut).await?;
    match registre.deposer(jti.clone(), habilitation).await {
        Ok(()) => Ok(jti),
        Err(ErreurHabilitation::Indisponible) => Err(ErreurJeton::Indisponible),
        Err(_) => Err(ErreurJeton::Invalide),
    }
}

/// Relit l'habilitation de l'enveloppe par son `jeton_id` et la revérifie, sans interroger les
/// révocations : forme d'avant la story 1.10, gardée pour l'associé (arrêt A-14, point 7).
///
/// # Errors
/// Une variante de [`ErreurHabilitation`] par refus, ou registre indisponible.
pub async fn relire_et_verifier(
    registre: &dyn Habilitations,
    enveloppe: &Enveloppe,
    exigence: &Exigence,
    plafonds: Plafonds,
    maintenant: OccurredAt,
) -> Result<(), ErreurHabilitation> {
    let h = registre.lire(enveloppe.jeton_id()).await?;
    verifier_habilitation(h.as_ref(), enveloppe, exigence, plafonds, maintenant)
}

/// Relit l'habilitation de l'enveloppe par son `jeton_id`, la revérifie, puis interroge les
/// révocations (architecture § 3 : après la revérification).
///
/// # Errors
/// Une variante de [`ErreurHabilitation`] par refus ([`ErreurHabilitation::Revoquee`] si le
/// sujet ou la session est révoqué), ou registre ou révocations indisponibles.
pub async fn relire_et_verifier_revocations(
    registre: &dyn Habilitations,
    revocations: &dyn Revocations,
    enveloppe: &Enveloppe,
    exigence: &Exigence,
    plafonds: Plafonds,
    maintenant: OccurredAt,
) -> Result<(), ErreurHabilitation> {
    let h = registre.lire(enveloppe.jeton_id()).await?;
    verifier_habilitation(h.as_ref(), enveloppe, exigence, plafonds, maintenant)?;
    if let Some(h) = &h
        && revocations.est_revoque(h).await?
    {
        return Err(ErreurHabilitation::Revoquee);
    }
    Ok(())
}

impl From<ErreurRevocation> for ErreurHabilitation {
    fn from(e: ErreurRevocation) -> Self {
        match e {
            ErreurRevocation::Indisponible => Self::Indisponible,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use chrono::{Duration, TimeZone, Utc};
    use proptest::prelude::*;
    use uuid::Uuid;

    use super::*;
    use crate::audit::essai::enveloppe;
    use crate::revocation::{Deconnexion, revoque_par};

    fn t0() -> OccurredAt {
        OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap())
    }

    fn plus(s: i64) -> OccurredAt {
        OccurredAt(t0().0 + Duration::seconds(s))
    }

    fn portee(p: &str) -> Portee {
        Portee::try_from(p).unwrap()
    }

    /// Habilitation de l'acteur des enveloppes d'essai (`sujet-fictif-1`, associé, personne).
    fn hab() -> Habilitation {
        Habilitation {
            sujet: ActeurId::try_from("sujet-fictif-1").unwrap(),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: [portee("associe.rfc.consentir")].into(),
            niveau: Niveau(2),
            expire_le: plus(300),
            emis_le: plus(-5),
            session: Some(SessionId::try_from("sid-fictif-1").unwrap()),
        }
    }

    fn exigence() -> Exigence {
        Exigence {
            portee: portee("associe.rfc.consentir"),
            niveau_requis: Niveau(2),
            personne_seulement: true,
        }
    }

    const LARGES: Plafonds = Plafonds {
        role: Niveau(3),
        entite: Niveau(3),
    };

    fn verifier(
        h: Option<&Habilitation>,
        ex: &Exigence,
        p: Plafonds,
    ) -> Result<(), ErreurHabilitation> {
        verifier_habilitation(h, &enveloppe(Uuid::nil(), 1, 1), ex, p, t0())
    }

    // @happy — habilitation valide.
    #[test]
    fn habilitation_valide() {
        assert_eq!(verifier(Some(&hab()), &exigence(), LARGES), Ok(()));
    }

    // @negative — les quatre refus : absente, expirée, hors portée, niveau insuffisant.
    #[test]
    fn quatre_refus() {
        use ErreurHabilitation as E;
        assert_eq!(verifier(None, &exigence(), LARGES), Err(E::Absente));
        let expiree = Habilitation {
            expire_le: t0(),
            ..hab()
        };
        assert_eq!(
            verifier(Some(&expiree), &exigence(), LARGES),
            Err(E::Expiree)
        );
        let ailleurs = Exigence {
            portee: portee("associe.rfc.objecter"),
            ..exigence()
        };
        assert_eq!(
            verifier(Some(&hab()), &ailleurs, LARGES),
            Err(E::HorsPortee)
        );
        let haut = Exigence {
            niveau_requis: Niveau(3),
            ..exigence()
        };
        assert_eq!(
            verifier(Some(&hab()), &haut, LARGES),
            Err(E::NiveauInsuffisant)
        );
    }

    // @negative — le plafond le plus strict l'emporte : rôle ou entité sous le requis.
    #[test]
    fn plafond_du_role_ou_de_l_entite() {
        let role_bas = Plafonds {
            role: Niveau(1),
            entite: Niveau(3),
        };
        let entite_basse = Plafonds {
            role: Niveau(3),
            entite: Niveau(1),
        };
        for p in [role_bas, entite_basse] {
            assert_eq!(
                verifier(Some(&hab()), &exigence(), p),
                Err(ErreurHabilitation::NiveauInsuffisant)
            );
        }
    }

    // @security — un agent sur une commande réservée à une personne, même avec la portée ;
    // une enveloppe qui ne correspond pas à l'habilitation.
    #[test]
    fn agent_et_discordance() {
        let agent = Habilitation {
            nature_acteur: NatureActeur::Agent,
            ..hab()
        };
        // L'enveloppe d'essai déclare une personne : l'agent est d'abord discordant…
        assert_eq!(
            verifier(Some(&agent), &exigence(), LARGES),
            Err(ErreurHabilitation::Discordante)
        );
        // … et refusé comme non humain quand l'enveloppe dit vrai.
        let mut v = serde_json::to_value(enveloppe(Uuid::nil(), 1, 1)).unwrap();
        v["nature_acteur"] = "agent".into();
        let env_agent: Enveloppe = serde_json::from_value(v).unwrap();
        assert_eq!(
            verifier_habilitation(Some(&agent), &env_agent, &exigence(), LARGES, t0()),
            Err(ErreurHabilitation::ActeurNonHumain)
        );
        let sans_personne = Exigence {
            personne_seulement: false,
            ..exigence()
        };
        assert_eq!(
            verifier_habilitation(Some(&agent), &env_agent, &sans_personne, LARGES, t0()),
            Ok(())
        );
        let autre = Habilitation {
            sujet: ActeurId::try_from("sujet-fictif-2").unwrap(),
            ..hab()
        };
        assert_eq!(
            verifier(Some(&autre), &exigence(), LARGES),
            Err(ErreurHabilitation::Discordante)
        );
    }

    struct RegistreEssai(Mutex<BTreeMap<JetonId, Habilitation>>);

    #[async_trait]
    impl Habilitations for RegistreEssai {
        async fn deposer(&self, jti: JetonId, h: Habilitation) -> Result<(), ErreurHabilitation> {
            self.0.lock().unwrap().insert(jti, h);
            Ok(())
        }
        async fn lire(&self, jti: &JetonId) -> Result<Option<Habilitation>, ErreurHabilitation> {
            Ok(self.0.lock().unwrap().get(jti).cloned())
        }
    }

    // @edge — expiration entre l'entrée et le traitement : acceptée à l'entrée, refusée au
    // traitement, relue par `jti`.
    #[tokio::test]
    async fn expiration_entre_entree_et_traitement() {
        let r = RegistreEssai(Mutex::new(BTreeMap::new()));
        let h = Habilitation {
            expire_le: plus(1),
            ..hab()
        };
        r.deposer(JetonId::try_from("jti-fictif-1").unwrap(), h)
            .await
            .unwrap();
        let e = enveloppe(Uuid::nil(), 1, 1);
        assert_eq!(
            relire_et_verifier(&r, &e, &exigence(), LARGES, t0()).await,
            Ok(())
        );
        assert_eq!(
            relire_et_verifier(&r, &e, &exigence(), LARGES, plus(1)).await,
            Err(ErreurHabilitation::Expiree)
        );
        let vide = RegistreEssai(Mutex::new(BTreeMap::new()));
        assert_eq!(
            relire_et_verifier(&vide, &e, &exigence(), LARGES, t0()).await,
            Err(ErreurHabilitation::Absente)
        );
    }

    /// Une seule déconnexion tenue, ou la panne.
    struct UneRevocation(Option<Deconnexion>);

    #[async_trait]
    impl Revocations for UneRevocation {
        async fn revoquer(&self, _: Deconnexion) -> Result<(), ErreurRevocation> {
            Ok(())
        }
        async fn est_revoque(&self, h: &Habilitation) -> Result<bool, ErreurRevocation> {
            self.0
                .as_ref()
                .map(|d| revoque_par(d, h))
                .ok_or(ErreurRevocation::Indisponible)
        }
    }

    // @happy @security — session fermée : la commande suivante est refusée (révoquée) ; une
    // autre session passe ; le registre des révocations en panne n'est pas un refus. Une
    // habilitation déjà refusée pour une autre raison garde son refus.
    #[tokio::test]
    async fn revocation_interrogee_apres_la_reverification() {
        let r = RegistreEssai(Mutex::new(BTreeMap::new()));
        r.deposer(JetonId::try_from("jti-fictif-1").unwrap(), hab())
            .await
            .unwrap();
        let e = enveloppe(Uuid::nil(), 1, 1);
        let sid = |s: &str| SessionId::try_from(s).unwrap();
        let fermee = UneRevocation(Some(
            Deconnexion::new(None, Some(sid("sid-fictif-1")), t0()).unwrap(),
        ));
        assert_eq!(
            relire_et_verifier_revocations(&r, &fermee, &e, &exigence(), LARGES, t0()).await,
            Err(ErreurHabilitation::Revoquee)
        );
        let autre = UneRevocation(Some(
            Deconnexion::new(None, Some(sid("sid-fictif-2")), t0()).unwrap(),
        ));
        assert_eq!(
            relire_et_verifier_revocations(&r, &autre, &e, &exigence(), LARGES, t0()).await,
            Ok(())
        );
        assert_eq!(
            relire_et_verifier_revocations(&r, &UneRevocation(None), &e, &exigence(), LARGES, t0())
                .await,
            Err(ErreurHabilitation::Indisponible)
        );
        assert_eq!(
            relire_et_verifier_revocations(&r, &fermee, &e, &exigence(), LARGES, plus(300)).await,
            Err(ErreurHabilitation::Expiree)
        );
    }

    // @edge — forme des portées.
    #[test]
    fn forme_des_portees() {
        assert!(Portee::try_from("associe.rfc.consentir").is_ok());
        for p in ["", "Associe", "a b", "é", &"a".repeat(65)] {
            assert_eq!(Portee::try_from(p), Err(ErreurForme::Portee), "{p}");
        }
    }

    proptest! {
        // @edge — propriété : plafond(a, b) ≤ a et ≤ b, et vaut l'un des deux.
        #[test]
        fn plafond_borne(a in any::<u8>(), b in any::<u8>()) {
            let p = plafond(Niveau(a), Niveau(b));
            prop_assert!(p <= Niveau(a));
            prop_assert!(p <= Niveau(b));
            prop_assert!(p == Niveau(a) || p == Niveau(b));
        }
    }
}
