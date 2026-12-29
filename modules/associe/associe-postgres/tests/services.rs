//! Story 4.5b contre un vrai PostgreSQL (gate `services`, `harness/run-services.sh`) : le service
//! de l'associé sur [`JournalPostgres`], sous le rôle applicatif. Ignorés par défaut ; flux neufs à
//! chaque test (le rôle applicatif ne peut rien nettoyer).
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::many_single_char_names,
    reason = "cible de test : un échec de connexion ou d'assertion est l'échec voulu du gate"
)]

use std::sync::Arc;

use associe_application::lecture::SourceTrousseau;
use associe_application::{
    CommandeRecue, Emetteur, JournalAudit, Lecture, Politique, Projection, ServiceAssocie,
};
use associe_postgres::JournalPostgres;
use chrono::{TimeZone, Utc};
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::{Verdict, verifier_chaine};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, MessageId, NatureActeur, Role, TraceId};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::faits::MessageTraite;
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::{HabilitationsMemoire, RevocationsMemoire, SignataireLocal};
use kongruenz_postgres::MagasinAuditPostgres;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

const PORTEES: [&str; 2] = ["associe.rfc.proposer", "associe.rfc.consentir"];

fn maintenant() -> OccurredAt {
    OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap())
}

async fn journal() -> Arc<JournalPostgres> {
    assert!(
        std::env::var_os("KZ_SERVICES").is_some(),
        "KZ_SERVICES absent : jouer par harness/run-services.sh"
    );
    let url = std::env::var("KZ_PG_APP").expect("KZ_PG_APP absent");
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("connexion à la base de test");
    Arc::new(JournalPostgres::new(MagasinAuditPostgres::new(pool)))
}

async fn emetteur(h: &HabilitationsMemoire, n: u8) -> Emetteur {
    let e = Emetteur {
        acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
        nature: NatureActeur::Personne,
        role: Role::try_from("associe").unwrap(),
        jeton_id: JetonId::try_from(format!("jti-pg-{n}-{}", Uuid::now_v7().simple())).unwrap(),
    };
    h.deposer(
        e.jeton_id.clone(),
        Habilitation {
            sujet: e.acteur.clone(),
            nature_acteur: NatureActeur::Personne,
            role: e.role.clone(),
            portees: PORTEES
                .iter()
                .map(|p| Portee::try_from(*p).unwrap())
                .collect(),
            niveau: Niveau(2),
            expire_le: OccurredAt(maintenant().0 + chrono::Duration::seconds(300)),
            emis_le: maintenant(),
            session: None,
        },
    )
    .await
    .unwrap();
    e
}

fn commande(v: serde_json::Value, e: &Emetteur) -> CommandeRecue {
    let c: contrat::Commande = serde_json::from_value(v).unwrap();
    CommandeRecue::depuis_contrat(
        c,
        e.clone(),
        maintenant(),
        TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap(),
    )
    .unwrap()
}

// @happy @edge — proposer puis consentir sur PostgreSQL : deux entrées chaînées et signées ; le
// même message rejoué rend le même accusé, marqué doublon, sans nouvelle entrée (flux 5) ; une
// vue neuve se reconstruit depuis la base et rend le fait « consentie ».
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn service_de_l_associe_sur_postgres() {
    let j = journal().await;
    let h = Arc::new(HabilitationsMemoire::new());
    let s = Arc::new(SignataireLocal::new("local-essai").unwrap());
    let horloge = Arc::new(FixedClock::new(maintenant()));
    let service = ServiceAssocie::new(
        j.clone(),
        h.clone(),
        Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330))),
        s.clone(),
        horloge.clone(),
        Politique::default(),
    )
    .unwrap();
    let (a1, a2) = (emetteur(&h, 1).await, emetteur(&h, 2).await);
    let p = Uuid::now_v7();
    let proposer = json!({
        "message_id": Uuid::now_v7().to_string(), "type": "associe.rfc.Proposer", "version": 1,
        "charge": { "proposition_id": p.to_string(),
                    "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } }
    });
    let consentir = json!({
        "message_id": Uuid::now_v7().to_string(), "type": "associe.rfc.Consentir", "version": 1,
        "charge": { "proposition_id": p.to_string(), "consentement": "consentir" }
    });
    service.executer(commande(proposer, &a1)).await.unwrap();
    let premier = service
        .executer(commande(consentir.clone(), &a2))
        .await
        .unwrap();
    let rejoue = service.executer(commande(consentir, &a2)).await.unwrap();
    assert!(!premier.doublon);
    assert!(rejoue.doublon);
    assert_eq!(rejoue.hash_entree, premier.hash_entree);
    let flux = StreamId::new("associe.rfc", p);
    let entrees = j.charger(&flux).await.unwrap();
    assert_eq!(entrees.len(), 2);
    assert!(matches!(
        verifier_chaine(&flux, &entrees, &s.trousseau()),
        Verdict::Intacte { entrees: 2, .. }
    ));
    // Une vue neuve, reconstruite depuis la base seule.
    let source = s.clone();
    let trousseau: SourceTrousseau = Arc::new(move || source.trousseau());
    let projection = Arc::new(Projection::new(trousseau.clone()));
    projection.reconstruire(j.as_ref()).await.unwrap();
    let lecture = Lecture::new(j.clone(), projection, trousseau, horloge);
    let mut apres = None;
    let mut vu = None;
    loop {
        let page = lecture.page_faits(apres, Some(200)).await.unwrap();
        let v = serde_json::to_value(&page).unwrap();
        for f in v["faits"].as_array().unwrap() {
            if f["flux_id"] == json!(p.to_string()) {
                vu = Some(f["etat"].clone());
            }
        }
        match v["suivant"].as_u64() {
            Some(n) => apres = Some(n),
            None => break,
        }
    }
    assert_eq!(vu, Some(json!("consentie")));
}

// @security @edge — SEC-011, NFR-E04 : ce qui est gardé se relit d'une connexion à l'autre : la même demande est
// un doublon, celle d'une autre personne un conflit. Un accusé d'avant TE-E09 (sans origine) ou des octets
// illisibles, déjà en base, sont un conflit, sans rien écrire (PO, 2026-12-29).
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn sec_011_octets_gardes_relus_par_l_associe() {
    let h = Arc::new(HabilitationsMemoire::new());
    let s = Arc::new(SignataireLocal::new("local-essai").unwrap());
    let service = |j: Arc<JournalPostgres>| {
        ServiceAssocie::new(
            j,
            h.clone(),
            Arc::new(RevocationsMemoire::new(chrono::Duration::seconds(330))),
            s.clone(),
            Arc::new(FixedClock::new(maintenant())),
            Politique::default(),
        )
        .unwrap()
    };
    let (a1, a2) = (emetteur(&h, 1).await, emetteur(&h, 2).await);
    let proposer = || {
        json!({
            "message_id": Uuid::now_v7().to_string(), "type": "associe.rfc.Proposer", "version": 1,
            "charge": { "proposition_id": Uuid::now_v7().to_string(),
                        "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } }
        })
    };
    let conflit = Some(contrat::CodeRefus::ConflitDeVersion);
    let c = proposer();
    let premier = service(journal().await);
    let origine = premier.executer(commande(c.clone(), &a1)).await.unwrap();
    let neuf = journal().await;
    let relu = service(neuf.clone());
    let rejeu = relu.executer(commande(c.clone(), &a1)).await.unwrap();
    assert!(rejeu.doublon);
    assert_eq!(rejeu.fait_id, origine.fait_id);
    assert_eq!(rejeu.hash_entree, origine.hash_entree);
    let refus = relu.executer(commande(c, &a2)).await.unwrap_err();
    assert_eq!(refus.code(), conflit);

    let ancien = serde_json::to_vec(&origine.vers_contrat().unwrap()).unwrap();
    for resultat in [ancien, b"{}".to_vec(), Vec::new(), b"\xff".to_vec()] {
        let c = proposer();
        let lire = |v: &serde_json::Value| Uuid::parse_str(v.as_str().unwrap()).unwrap();
        let message_id = MessageId(lire(&c["message_id"]));
        let traite = MessageTraite {
            message_id,
            resultat: resultat.clone(),
        };
        neuf.marquer(traite).await.unwrap();
        let refus = relu.executer(commande(c.clone(), &a1)).await.unwrap_err();
        assert_eq!(refus.code(), conflit, "{resultat:?}");
        let flux = StreamId::new("associe.rfc", lire(&c["charge"]["proposition_id"]));
        assert!(neuf.charger(&flux).await.unwrap().is_empty());
        assert_eq!(neuf.deja_traite(message_id).await, Ok(Some(resultat)));
    }
}
