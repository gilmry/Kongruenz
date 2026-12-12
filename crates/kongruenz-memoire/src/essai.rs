//! Aides de test partagées : une charge vide et une enveloppe fictive.

use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId,
    TypeMessage, Vocabulaire,
};
use kongruenz_kernel::event_store::Version;

/// Charge vide, valable pour tout type.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Rien {}

impl kongruenz_kernel::vocabulaire::Charge for Rien {
    fn convient_a(&self, _t: &TypeMessage) -> bool {
        true
    }
}

/// Une enveloppe fictive du flux `associe.rfc` de l'agrégat `agregat`, à la version `v`.
pub fn enveloppe(agregat: uuid::Uuid, v: u64) -> Enveloppe {
    Enveloppe::constructeur()
        .message_id(MessageId::new())
        .type_message(TypeMessage::new(
            Segment::try_from("associe").unwrap(),
            Segment::try_from("rfc").unwrap(),
            NomType::try_from("Proposee").unwrap(),
            std::num::NonZeroU64::MIN,
        ))
        .vocabulaire(Vocabulaire::AdconEvenement)
        .survenu_le(kongruenz_kernel::time::OccurredAt(
            chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, 12, 10, 0, 0).unwrap(),
        ))
        .agregat_id(agregat)
        .agregat_version(Version(v))
        .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
        .nature_acteur(NatureActeur::Personne)
        .role(Role::try_from("associe").unwrap())
        .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
        .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
        .cause(MessageId(uuid::Uuid::from_u128(1)))
        .construire()
        .unwrap()
}
