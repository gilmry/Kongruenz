//! La table des portées du déploiement (attente-l1, L1-5, option 1) et la règle de nature
//! d'acteur que le noyau revérifie, tirée de la table des actes du domaine.
//!
//! - `Demander` : `deploiement:demander` (agent demandeur, ou personne) ;
//! - `Autoriser` : `deploiement:autoriser:<env>`, la portée de l'environnement **de la commande** :
//!   un porteur de `deploiement:autoriser:dev` n'autorise pas une cible `production` ;
//! - `ConstaterApplication`, `ConstaterEchec` : `deploiement:rendre-compte` (l'exécutant).

use deploiement_domain::Acte;
use deploiement_domain::regles::exige_personne;
use kongruenz_contrat as contrat;

/// Portée de `Demander`.
pub const PORTEE_DEMANDER: &str = "deploiement:demander";

/// Portée de `Autoriser`, par environnement.
pub const PORTEES_AUTORISER: [(contrat::Environnement, &str); 3] = [
    (contrat::Environnement::Dev, "deploiement:autoriser:dev"),
    (
        contrat::Environnement::Staging,
        "deploiement:autoriser:staging",
    ),
    (
        contrat::Environnement::Production,
        "deploiement:autoriser:production",
    ),
];

/// Portée des deux constats de l'exécutant.
pub const PORTEE_RENDRE_COMPTE: &str = "deploiement:rendre-compte";

/// L'acte du domaine d'un type de commande ; `None` pour un fait ou un type d'un autre module.
#[must_use]
pub const fn acte_de(t: contrat::TypeMessage) -> Option<Acte> {
    use contrat::TypeMessage as T;
    match t {
        T::DeploiementDemander => Some(Acte::Demander),
        T::DeploiementAutoriser => Some(Acte::Autoriser),
        T::DeploiementConstaterApplication => Some(Acte::ConstaterApplication),
        T::DeploiementConstaterEchec => Some(Acte::ConstaterEchec),
        _ => None,
    }
}

/// Le type du fait que produit une commande (une commande → un fait).
#[must_use]
pub const fn fait_de(acte: Acte) -> contrat::TypeMessage {
    use contrat::TypeMessage as T;
    match acte {
        Acte::Demander => T::DeploiementDemandee,
        Acte::Autoriser => T::DeploiementAutorisee,
        Acte::ConstaterApplication => T::DeploiementAppliquee,
        Acte::ConstaterEchec => T::DeploiementEchouee,
    }
}

/// La portée qu'exige une charge du déploiement ; `None` pour une charge d'un autre module.
#[must_use]
pub fn portee_exigee(charge: &contrat::Charge) -> Option<&'static str> {
    match charge {
        contrat::Charge::Demander(_) => Some(PORTEE_DEMANDER),
        contrat::Charge::Autoriser(c) => PORTEES_AUTORISER
            .iter()
            .find(|(e, _)| *e == c.environnement)
            .map(|(_, p)| *p),
        contrat::Charge::ConstaterApplication(_) | contrat::Charge::ConstaterEchec(_) => {
            Some(PORTEE_RENDRE_COMPTE)
        }
        contrat::Charge::Proposer(_)
        | contrat::Charge::Consentir(_)
        | contrat::Charge::Objecter(_)
        | contrat::Charge::Signaler(_)
        | contrat::Charge::DeciderEscalade(_)
        | contrat::Charge::ProposerConstitution(_)
        | contrat::Charge::ConsentirConstitution(_)
        | contrat::Charge::AdmettreMembre(_)
        | contrat::Charge::RetirerMembre(_)
        | contrat::Charge::OuvrirMandat(_)
        | contrat::Charge::CloreMandat(_)
        | contrat::Charge::ReecrireForme(_)
        | contrat::Charge::DurcirPlafond(_)
        | contrat::Charge::ProposerDecision(_)
        | contrat::Charge::Voter(_)
        | contrat::Charge::ConstaterResultat(_) => None,
    }
}

/// L'exigence « personne seulement » du noyau pour un acte : lue dans la table des actes du
/// domaine, jamais codée en dur (attente-l1, L1-5).
#[must_use]
pub fn personne_seulement(acte: Acte) -> bool {
    exige_personne(acte)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::habilitation::Portee;

    // @edge — chaque portée a la forme du noyau ; une par environnement, distinctes.
    #[test]
    fn portees_bien_formees_et_distinctes() {
        let mut toutes = vec![PORTEE_DEMANDER, PORTEE_RENDRE_COMPTE];
        toutes.extend(PORTEES_AUTORISER.iter().map(|(_, p)| *p));
        for p in &toutes {
            assert!(Portee::try_from(*p).is_ok(), "{p}");
        }
        let mut uniques = toutes.clone();
        uniques.sort_unstable();
        uniques.dedup();
        assert_eq!(uniques.len(), toutes.len());
    }

    // @security — la portée d'`Autoriser` dépend de l'environnement de la commande.
    #[test]
    fn portee_d_autoriser_par_environnement() {
        let charge = |env: &str| -> contrat::Charge {
            serde_json::from_value(serde_json::json!({
                "demande_id": "0193b8a0-0000-7000-8000-000000000011",
                "application": "taginy",
                "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
                "environnement": env,
                "substrat": "poste-k3d",
                "autorisation": "autoriser"
            }))
            .unwrap()
        };
        assert_eq!(
            portee_exigee(&charge("dev")),
            Some("deploiement:autoriser:dev")
        );
        assert_eq!(
            portee_exigee(&charge("staging")),
            Some("deploiement:autoriser:staging")
        );
        assert_eq!(
            portee_exigee(&charge("production")),
            Some("deploiement:autoriser:production")
        );
    }

    // @security — seul `Autoriser` exige une personne au noyau ; les quatre commandes ont un acte.
    #[test]
    fn nature_par_commande() {
        use contrat::TypeMessage as T;
        assert_eq!(
            acte_de(T::DeploiementAutoriser).map(personne_seulement),
            Some(true)
        );
        for t in [
            T::DeploiementDemander,
            T::DeploiementConstaterApplication,
            T::DeploiementConstaterEchec,
        ] {
            assert_eq!(acte_de(t).map(personne_seulement), Some(false), "{t:?}");
        }
        for t in [
            T::DeploiementDemandee,
            T::RfcProposer,
            T::DeploiementAutorisee,
        ] {
            assert_eq!(acte_de(t), None, "{t:?}");
        }
    }
}
