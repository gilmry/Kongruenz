//! Idempotence des commandes (SEC-011, NFR-E04) : ce qui est gardé d'un message traité, et la seule
//! comparaison qui décide d'un doublon.
//!
//! Un `message_id` déjà traité ne rend l'accusé d'origine qu'à l'acteur qui l'a envoyé, pour la même
//! demande. [`MessageTraite::garder`] écrit l'accusé **avec son origine** ; [`reconnaitre`] ne le rend
//! que si l'origine est la même. Tout écart, une ligne sans origine ou illisible ne rendent rien :
//! l'appelant refuse par un conflit, jamais par un doublon ni une panne.
//!
//! Une ligne illisible ou sans origine se voit : une ligne sur la sortie d'erreur, comme le binaire,
//! qui ne dit que le module et la nature du problème, jamais le contenu de la ligne ni qui demande.
//!
//! Ni la trace, ni l'heure, ni le jeton n'entrent dans l'origine : ils changent à chaque renvoi honnête.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::audit::{ErreurAudit, flux_de};
use crate::enveloppe::{ActeurId, Enveloppe, TypeMessage};
use crate::event_store::{Hash32, sha256};
use crate::faits::MessageTraite;
use crate::vocabulaire::Charge;

/// Version de la forme gardée.
const FORME: u8 = 1;

/// Qui a envoyé le message, sur quel flux, et l'empreinte de toute la demande.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Origine {
    acteur: ActeurId,
    #[serde(rename = "type")]
    type_message: TypeMessage,
    flux_type: String,
    flux_id: Uuid,
    /// SHA-256 du type (et sa version), de la cause et de la charge.
    empreinte: Hash32,
}

impl Origine {
    fn de<C: Charge>(commande: &Enveloppe, charge: &C) -> Result<Self, ErreurAudit> {
        let demande = serde_json::to_vec(&(commande.type_message(), commande.cause(), charge))
            .map_err(|_| ErreurAudit::Serialisation)?;
        let flux = flux_de(commande);
        Ok(Self {
            acteur: commande.acteur().clone(),
            type_message: commande.type_message().clone(),
            flux_type: flux.aggregate_type,
            flux_id: flux.aggregate_id,
            empreinte: sha256(&demande),
        })
    }
}

/// La forme gardée dans `resultat`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Garde<A> {
    v: u8,
    origine: Origine,
    accuse: A,
}

impl MessageTraite {
    /// Le message traité de `commande` : son accusé, avec son origine.
    ///
    /// # Errors
    /// [`ErreurAudit::Serialisation`] si la charge ou l'accusé ne se sérialise pas.
    pub fn garder<C: Charge, A: Serialize>(
        commande: &Enveloppe,
        charge: &C,
        accuse: &A,
    ) -> Result<Self, ErreurAudit> {
        let garde = Garde {
            v: FORME,
            origine: Origine::de(commande, charge)?,
            accuse,
        };
        Ok(Self {
            message_id: commande.message_id(),
            resultat: serde_json::to_vec(&garde).map_err(|_| ErreurAudit::Serialisation)?,
        })
    }
}

/// Pourquoi une ligne ne rend pas son accusé. L'appelant répond toujours par un conflit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ecart {
    /// Le message est celui d'une autre personne ou d'une autre demande : rien d'anormal en base.
    AutreOrigine,
    /// Un accusé nu, écrit avant que l'origine soit gardée.
    SansOrigine,
    /// Ni la forme gardée, ni un accusé nu : ligne corrompue, ou d'une forme inconnue.
    Illisible,
}

impl Ecart {
    /// Le niveau et le texte pour l'exploitant ; `None` si la base n'a rien d'anormal.
    const fn avis(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::AutreOrigine => None,
            Self::SansOrigine => Some(("avertissement", "ligne sans origine")),
            Self::Illisible => Some(("erreur", "ligne illisible")),
        }
    }
}

fn lire<A: DeserializeOwned>(resultat: &[u8], origine: &Origine) -> Result<A, Ecart> {
    match serde_json::from_slice::<Garde<A>>(resultat) {
        Ok(g) if g.v != FORME => Err(Ecart::Illisible),
        Ok(g) if g.origine == *origine => Ok(g.accuse),
        Ok(_) => Err(Ecart::AutreOrigine),
        Err(_) if serde_json::from_slice::<A>(resultat).is_ok() => Err(Ecart::SansOrigine),
        Err(_) => Err(Ecart::Illisible),
    }
}

/// L'accusé gardé dans `resultat`, si `commande` est bien la demande qu'il acquitte ; `None` sinon.
///
/// Une ligne illisible (erreur) ou sans origine (avertissement) est signalée à l'exploitant.
#[must_use]
pub fn reconnaitre<C: Charge, A: DeserializeOwned>(
    resultat: &[u8],
    commande: &Enveloppe,
    charge: &C,
) -> Option<A> {
    let origine = Origine::de(commande, charge).ok()?;
    let ecart = match lire(resultat, &origine) {
        Ok(accuse) => return Some(accuse),
        Err(ecart) => ecart,
    };
    if let Some((niveau, probleme)) = ecart.avis() {
        let module = &commande.type_message().module;
        eprintln!("kongruenz: {niveau} : {module} : {probleme} dans messages_traites");
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "cible de test")]
    use super::*;
    use crate::audit::essai::{ChargeEssai, enveloppe};
    use serde_json::{Value, json};

    fn retouchee(e: &Enveloppe, champ: &str, valeur: Value) -> Enveloppe {
        let mut v = serde_json::to_value(e).unwrap();
        v[champ] = valeur;
        serde_json::from_value(v).unwrap()
    }

    fn cas() -> (Enveloppe, ChargeEssai, Vec<u8>) {
        let c = ChargeEssai {
            objet: Uuid::now_v7(),
            rang: 1,
        };
        let e = enveloppe(c.objet, 1, 1);
        let garde = MessageTraite::garder(&e, &c, &json!("accusé")).unwrap();
        assert_eq!(garde.message_id, e.message_id());
        (e, c, garde.resultat)
    }

    // @happy @edge — SEC-011, NFR-E04 : la même demande retrouve son accusé, même sous une autre trace, à une
    // autre heure, sous un autre jeton.
    #[test]
    fn meme_origine_accuse_rendu() {
        let (e, c, octets) = cas();
        let renvois = [
            e.clone(),
            retouchee(&e, "trace_id", json!("0af7651916cd43dd8448eb211c80319c")),
            retouchee(&e, "survenu_le", json!("2027-01-01T00:00:00Z")),
            retouchee(&e, "jeton_id", json!("jti-fictif-renouvele")),
        ];
        for r in renvois {
            assert_eq!(
                reconnaitre::<_, Value>(&octets, &r, &c),
                Some(json!("accusé"))
            );
        }
    }

    // @security — SEC-011 : chaque partie de l'origine compte.
    #[test]
    fn sec_011_tout_ecart_d_origine_ne_rend_rien() {
        let (e, c, octets) = cas();
        let mut type_message = serde_json::to_value(e.type_message()).unwrap();
        type_message["version"] = json!(2);
        for (champ, valeur) in [
            ("acteur", json!("sujet-fictif-autre")),
            ("agregat_id", json!(Uuid::now_v7())),
            ("cause", json!(Uuid::now_v7())),
            ("type_message", type_message),
        ] {
            let autre = retouchee(&e, champ, valeur);
            assert_ne!(autre, e, "{champ}");
            assert_eq!(
                reconnaitre::<_, Value>(&octets, &autre, &c),
                None,
                "{champ}"
            );
        }
        let autre = ChargeEssai { rang: 2, ..c };
        assert_eq!(reconnaitre::<_, Value>(&octets, &e, &autre), None);
    }

    // @security — SEC-011 : un accusé nu (d'avant cette forme), une forme inconnue ou des octets illisibles ne
    // rendent rien.
    #[test]
    fn sec_011_ligne_sans_origine_ou_illisible_ne_rend_rien() {
        let (e, c, octets) = cas();
        let garde: Value = serde_json::from_slice(&octets).unwrap();
        let mut future = garde.clone();
        future["v"] = json!(2);
        let mut libre = garde.clone();
        libre["commentaire"] = json!("libre");
        for v in [garde["accuse"].clone(), json!({}), future, libre] {
            let octets = serde_json::to_vec(&v).unwrap();
            assert_eq!(reconnaitre::<_, Value>(&octets, &e, &c), None, "{v}");
        }
        assert_eq!(reconnaitre::<_, Value>(b"", &e, &c), None);
        assert_eq!(reconnaitre::<_, Value>(b"\xff", &e, &c), None);
    }

    /// Un accusé strict, comme celui du contrat.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct AccuseEssai {
        fait: String,
    }

    const SONDE: &str = "KZ_SONDE_JOURNAL";
    const SEMEE: &str = "donnee-semee-dans-la-ligne";

    /// Ce que le processus écrit sur sa sortie d'erreur quand `test` se rejoue seul : le vrai journal
    /// de l'exploitant, pas un double.
    fn journal(test: &str) -> Vec<String> {
        let sortie = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture"])
            .arg(format!("idempotence::tests::{test}"))
            .env(SONDE, "1")
            .output()
            .unwrap();
        assert!(sortie.status.success());
        let ecrit = String::from_utf8(sortie.stderr).unwrap();
        ecrit.lines().map(str::to_owned).collect()
    }

    /// Lit `octets` sous la commande du cas ; rend l'accusé, s'il est reconnu.
    fn lire(octets: &[u8], e: &Enveloppe, c: &ChargeEssai) -> Option<AccuseEssai> {
        reconnaitre(octets, e, c)
    }

    /// Une ligne d'avant TE-E09 : l'accusé nu.
    fn ancienne() -> Vec<u8> {
        serde_json::to_vec(&AccuseEssai { fait: SEMEE.into() }).unwrap()
    }

    // @happy @edge — SEC-011 : l'exploitant voit une ligne illisible (erreur) et une ligne sans origine
    // (avertissement), avec le module ; un doublon honnête et le message d'autrui n'écrivent rien.
    #[test]
    fn ligne_corrompue_ou_ancienne_journalisee() {
        let (e, c, _) = cas();
        if std::env::var_os(SONDE).is_some() {
            let accuse = AccuseEssai { fait: SEMEE.into() };
            let garde = MessageTraite::garder(&e, &c, &accuse).unwrap().resultat;
            let autrui = retouchee(&e, "acteur", json!("sujet-fictif-autre"));
            assert_eq!(lire(&garde, &e, &c), Some(accuse));
            assert_eq!(lire(&garde, &autrui, &c), None);
            assert_eq!(lire(b"{}", &e, &c), None);
            assert_eq!(lire(&ancienne(), &e, &c), None);
            let mut future: Value = serde_json::from_slice(&garde).unwrap();
            future["v"] = json!(FORME + 1);
            let future = serde_json::to_vec(&future).unwrap();
            assert_eq!(lire(&future, &e, &c), None);
            return;
        }
        let module = &e.type_message().module;
        let illisible =
            format!("kongruenz: erreur : {module} : ligne illisible dans messages_traites");
        let attendu = [
            illisible.clone(),
            format!(
                "kongruenz: avertissement : {module} : ligne sans origine dans messages_traites"
            ),
            // Une version de forme inconnue ne se tait pas non plus.
            illisible,
        ];
        assert_eq!(journal("ligne_corrompue_ou_ancienne_journalisee"), attendu);
    }

    // @security — NFR-E02, SEC-011 : le journal ne dit rien de la ligne ni de la personne : ni octets, ni
    // message, acteur, jeton, trace ou objet.
    #[test]
    fn sec_011_journal_sans_donnee_ni_identite() {
        let objet = Uuid::from_u128(0x0123_4567_89ab_cdef);
        let c = ChargeEssai { objet, rang: 1 };
        let e = retouchee(&enveloppe(objet, 1, 1), "message_id", json!(objet));
        if std::env::var_os(SONDE).is_some() {
            let mut inconnue = serde_json::to_value(cas().0).unwrap();
            inconnue["libre"] = json!(SEMEE);
            let inconnue = serde_json::to_vec(&inconnue).unwrap();
            for octets in [ancienne(), inconnue, SEMEE.into()] {
                assert_eq!(lire(&octets, &e, &c), None);
            }
            return;
        }
        let lignes = journal("sec_011_journal_sans_donnee_ni_identite");
        assert_eq!(lignes.len(), 3, "{lignes:?}");
        let dit = lignes.join(" ");
        let jeton = e.jeton_id().to_string();
        for tu in [
            SEMEE,
            &objet.to_string(),
            e.acteur().as_str(),
            &jeton,
            e.trace_id().as_str(),
        ] {
            assert!(!dit.contains(tu), "{tu} : {dit}");
        }
    }
}
