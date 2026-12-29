//! Idempotence des commandes (SEC-011, NFR-E04) : ce qui est gardé d'un message traité, et la seule
//! comparaison qui décide d'un doublon.
//!
//! Un `message_id` déjà traité ne rend l'accusé d'origine qu'à l'acteur qui l'a envoyé, pour la même
//! demande. [`MessageTraite::garder`] écrit l'accusé **avec son origine** ; [`reconnaitre`] ne le rend
//! que si l'origine est la même. Tout écart, une ligne sans origine ou illisible ne rendent rien :
//! l'appelant refuse par un conflit, jamais par un doublon ni une panne.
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

/// L'accusé gardé dans `resultat`, si `commande` est bien la demande qu'il acquitte ; `None` sinon.
#[must_use]
pub fn reconnaitre<C: Charge, A: DeserializeOwned>(
    resultat: &[u8],
    commande: &Enveloppe,
    charge: &C,
) -> Option<A> {
    let garde: Garde<A> = serde_json::from_slice(resultat).ok()?;
    let origine = Origine::de(commande, charge).ok()?;
    (garde.v == FORME && garde.origine == origine).then_some(garde.accuse)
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
}
