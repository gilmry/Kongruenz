//! Story 1.7 contre un vrai PostgreSQL (gate `services`, `harness/run-services.sh`).
//!
//! Ignorés par défaut : ils ne tournent qu'avec `--ignored` et `KZ_SERVICES=1`, sur une base
//! éphémère où la migration 0001 est appliquée. Chaque test travaille sur des flux neufs (le rôle
//! applicatif ne peut rien nettoyer) ; `--test-threads=1` parce que l'un d'eux redescend puis
//! remonte la migration.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::many_single_char_names,
    reason = "cible de test : un échec de connexion ou d'assertion est l'échec voulu du gate"
)]

use std::num::NonZeroU64;

use chrono::{TimeZone, Utc};
use kongruenz_kernel::audit::{RaisonRupture, Verdict, sceller, verifier_chaine};
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId,
    TypeMessage, Vocabulaire,
};
use kongruenz_kernel::event_store::{StreamId, Version};
use kongruenz_kernel::faits::{
    ErreurAuditer, ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
    auditer,
};
use kongruenz_kernel::time::OccurredAt;
use kongruenz_kernel::vocabulaire::Charge;
use kongruenz_memoire::SignataireLocal;
use kongruenz_postgres::{
    MIGRATION_0001_DESCENDANTE, MIGRATION_0001_MONTANTE, MIGRATION_0002_DESCENDANTE,
    MIGRATION_0002_MONTANTE, MagasinAuditPostgres,
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Executor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposee {
    zeta: u32,
    alpha: String,
}

impl Charge for Proposee {
    fn convient_a(&self, t: &TypeMessage) -> bool {
        t.nom_qualifie() == "associe.rfc.Proposee"
    }
}

fn url(var: &str) -> String {
    assert!(
        std::env::var_os("KZ_SERVICES").is_some(),
        "KZ_SERVICES absent : jouer par harness/run-services.sh"
    );
    std::env::var(var).unwrap_or_else(|_| panic!("{var} absent"))
}

async fn pool(var: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(4)
        .connect(&url(var))
        .await
        .expect("connexion à la base de test")
}

async fn magasin() -> MagasinAuditPostgres {
    MagasinAuditPostgres::new(pool("KZ_PG_APP").await)
}

fn enveloppe(agregat: Uuid, v: u64) -> Enveloppe {
    Enveloppe::constructeur()
        .message_id(MessageId::new())
        .type_message(TypeMessage::new(
            Segment::try_from("associe").expect("segment"),
            Segment::try_from("rfc").expect("segment"),
            NomType::try_from("Proposee").expect("nom"),
            NonZeroU64::MIN,
        ))
        .vocabulaire(Vocabulaire::AdconEvenement)
        .survenu_le(OccurredAt(Utc.timestamp_nanos(
            1_797_000_000_123_456_789 + i64::try_from(v).expect("v"),
        )))
        .agregat_id(agregat)
        .agregat_version(Version(v))
        .acteur(ActeurId::try_from("sujet-fictif-1").expect("acteur"))
        .nature_acteur(NatureActeur::Personne)
        .role(Role::try_from("associe").expect("role"))
        .jeton_id(JetonId::try_from("jti-fictif-1").expect("jti"))
        .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").expect("trace"))
        .cause(MessageId(Uuid::from_u128(1)))
        .construire()
        .expect("enveloppe")
}

fn flux(agregat: Uuid) -> StreamId {
    StreamId::new("associe.rfc", agregat)
}

async fn faire(
    m: &MagasinAuditPostgres,
    s: &SignataireLocal,
    agregat: Uuid,
    v: u64,
    commande: MessageId,
) -> Result<(), ErreurAuditer> {
    let c = Proposee {
        zeta: u32::try_from(v).expect("v"),
        alpha: "é".into(),
    };
    auditer(m, s, enveloppe(agregat, v), &c, commande, &v)
        .await
        .map(|_| ())
}

// @happy — ajout, relecture à l'identique, vérification de la chaîne, messages traités.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn ajout_relecture_verification() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let agregat = Uuid::now_v7();
    let mut ecrites = Vec::new();
    for v in 1..=3 {
        let commande = MessageId::new();
        let c = Proposee {
            zeta: u32::try_from(v).expect("v"),
            alpha: "é".into(),
        };
        let f = auditer(&m, &s, enveloppe(agregat, v), &c, commande, &v)
            .await
            .expect("auditer");
        ecrites.push(f.entree().clone());
        assert_eq!(
            m.deja_traite(commande).await,
            Ok(Some(v.to_string().into_bytes()))
        );
    }
    let relues = m.charger(&flux(agregat)).await.expect("charger");
    assert_eq!(relues, ecrites);
    assert_eq!(
        verifier_chaine(&flux(agregat), &relues, &s.trousseau()),
        Verdict::Intacte {
            entrees: 3,
            dernier_hash: Some(ecrites[2].hash_entree)
        }
    );
    assert_eq!(m.deja_traite(MessageId::new()).await, Ok(None));
}

// @happy et @negative — un acte sans effet est marqué sans entrée, dans la même table que les
// messages des ajouts : un second marquage, ou un ajout sous le même message, est refusé.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn marquage_sans_entree() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let commande = MessageId::new();
    m.marquer(MessageTraite {
        message_id: commande,
        resultat: b"premier".to_vec(),
    })
    .await
    .expect("marquer");
    assert_eq!(
        m.marquer(MessageTraite {
            message_id: commande,
            resultat: b"second".to_vec(),
        })
        .await,
        Err(ErreurMagasin::DejaTraite)
    );
    assert_eq!(m.deja_traite(commande).await, Ok(Some(b"premier".to_vec())));
    let agregat = Uuid::now_v7();
    assert_eq!(
        faire(&m, &s, agregat, 1, commande).await,
        Err(ErreurAuditer::Magasin(ErreurMagasin::DejaTraite))
    );
    assert!(m.charger(&flux(agregat)).await.expect("charger").is_empty());
}

// @edge — deux écritures concurrentes sur la même version : une seule gagne, l'autre
// conflit_de_version ; rien d'autre n'est écrit. Les deux entrées sont scellées sur le même
// prédécesseur AVANT l'ajout : la course se joue au magasin (transaction, contrainte d'unicité),
// pas dans `sceller` qui refuserait plus tôt une version déjà prise.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn concurrence_de_version() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let agregat = Uuid::now_v7();
    faire(&m, &s, agregat, 1, MessageId::new())
        .await
        .expect("v1");
    for v in 2..=6 {
        let precedent = m.charger(&flux(agregat)).await.expect("charger").pop();
        let c = Proposee {
            zeta: 0,
            alpha: "é".into(),
        };
        let x = sceller(precedent.as_ref(), enveloppe(agregat, v), &c, &s)
            .await
            .expect("sceller");
        let y = sceller(precedent.as_ref(), enveloppe(agregat, v), &c, &s)
            .await
            .expect("sceller");
        let traite = || MessageTraite {
            message_id: MessageId::new(),
            resultat: Vec::new(),
        };
        let (ra, rb) = tokio::join!(m.ajouter(x, traite()), m.ajouter(y, traite()));
        let gagnants = [&ra, &rb].iter().filter(|r| r.is_ok()).count();
        assert_eq!(gagnants, 1, "{ra:?} {rb:?}");
        let perdant = if ra.is_ok() { rb } else { ra };
        assert_eq!(
            perdant,
            Err(ErreurMagasin::ConflitDeVersion {
                attendue: Version(v + 1),
                recue: Version(v)
            })
        );
    }
    let relues = m.charger(&flux(agregat)).await.expect("charger");
    assert_eq!(relues.len(), 6);
    assert!(matches!(
        verifier_chaine(&flux(agregat), &relues, &s.trousseau()),
        Verdict::Intacte { .. }
    ));
}

// @edge — la même course par `auditer` : un seul gagnant ; le perdant perd au scellement ou au
// magasin selon l'ordre d'arrivée, et le contrat n'en voit qu'un code, `conflit_de_version`.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn concurrence_par_auditer() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let agregat = Uuid::now_v7();
    faire(&m, &s, agregat, 1, MessageId::new())
        .await
        .expect("v1");
    for v in 2..=6 {
        let (a, b) = tokio::join!(
            faire(&m, &s, agregat, v, MessageId::new()),
            faire(&m, &s, agregat, v, MessageId::new())
        );
        let gagnants = [&a, &b].iter().filter(|r| r.is_ok()).count();
        assert_eq!(gagnants, 1, "{a:?} {b:?}");
        let perdant = if a.is_ok() { b } else { a };
        let perdant = perdant.expect_err("perdant");
        assert_eq!(
            kongruenz_contrat::CodeRefus::depuis_auditer(&perdant),
            Some(kongruenz_contrat::CodeRefus::ConflitDeVersion),
            "{perdant:?}"
        );
    }
    let relues = m.charger(&flux(agregat)).await.expect("charger");
    assert_eq!(relues.len(), 6);
    assert!(matches!(
        verifier_chaine(&flux(agregat), &relues, &s.trousseau()),
        Verdict::Intacte { .. }
    ));
}

// @edge — message_id en double : refusé, rien n'est écrit ; version sautée : refusée.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn message_en_double_et_version_sautee() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let agregat = Uuid::now_v7();
    let commande = MessageId::new();
    faire(&m, &s, agregat, 1, commande).await.expect("v1");
    assert_eq!(
        faire(&m, &s, agregat, 2, commande).await,
        Err(ErreurAuditer::Magasin(ErreurMagasin::DejaTraite))
    );
    let entrees = m.charger(&flux(agregat)).await.expect("charger");
    assert_eq!(entrees.len(), 1);
    // Une entrée de version 3 scellée hors de l'ordre : le magasin la refuse.
    let mut sautee = entrees[0].clone();
    sautee.enveloppe = enveloppe(agregat, 3);
    assert_eq!(
        m.ajouter(
            sautee,
            MessageTraite {
                message_id: MessageId::new(),
                resultat: Vec::new()
            }
        )
        .await,
        Err(ErreurMagasin::ConflitDeVersion {
            attendue: Version(2),
            recue: Version(3)
        })
    );
    assert_eq!(m.charger(&flux(agregat)).await.expect("charger").len(), 1);
}

fn sqlstate(e: &sqlx::Error) -> Option<String> {
    match e {
        sqlx::Error::Database(d) => d.code().map(std::borrow::Cow::into_owned),
        _ => None,
    }
}

// @security — le rôle applicatif reçoit une erreur de droit (42501) sur UPDATE, DELETE et
// TRUNCATE ; la falsification passe par le rôle d'administration et la vérification la voit.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn ajout_seul_et_falsification_vue() {
    let m = magasin().await;
    let s = SignataireLocal::new("essai").expect("signataire");
    let agregat = Uuid::now_v7();
    for v in 1..=2 {
        faire(&m, &s, agregat, v, MessageId::new())
            .await
            .expect("faire");
    }
    let app = pool("KZ_PG_APP").await;
    for sql in [
        "UPDATE audit_entrees SET charge = '\\x7b7d'::bytea",
        "DELETE FROM audit_entrees",
        "TRUNCATE audit_entrees",
        "UPDATE messages_traites SET resultat = '\\x'::bytea",
        "DELETE FROM messages_traites",
        "TRUNCATE messages_traites",
    ] {
        let e = sqlx::query(sql)
            .execute(&app)
            .await
            .expect_err("le rôle applicatif ne retouche pas");
        assert_eq!(sqlstate(&e).as_deref(), Some("42501"), "{sql}");
    }
    let admin = pool("KZ_PG_ADMIN").await;
    sqlx::query(
        "UPDATE audit_entrees SET charge = '\\x7b7d'::bytea \
         WHERE flux_id = $1 AND version = 1",
    )
    .bind(agregat)
    .execute(&admin)
    .await
    .expect("falsification par l'administration de test");
    let relues = m.charger(&flux(agregat)).await.expect("charger");
    assert_eq!(
        verifier_chaine(&flux(agregat), &relues, &s.trousseau()),
        Verdict::Rompue {
            version: Version(1),
            raison: RaisonRupture::Charge
        }
    );
}

async fn instantane(admin: &PgPool) -> Vec<String> {
    let mut lignes = Vec::new();
    for sql in [
        "SELECT table_name || '.' || column_name || ':' || data_type || ':' || is_nullable \
         FROM information_schema.columns \
         WHERE table_name IN ('audit_entrees', 'messages_traites') ORDER BY 1",
        "SELECT conrelid::regclass || '.' || conname || ':' || pg_get_constraintdef(oid) \
         FROM pg_constraint \
         WHERE conrelid IN ('audit_entrees'::regclass, 'messages_traites'::regclass) ORDER BY 1",
        "SELECT grantee || ':' || table_name || ':' || privilege_type \
         FROM information_schema.role_table_grants \
         WHERE table_name IN ('audit_entrees', 'messages_traites') ORDER BY 1",
    ] {
        let l: Vec<String> = sqlx::query_scalar(sql)
            .fetch_all(admin)
            .await
            .expect("instantané");
        lignes.extend(l);
    }
    lignes
}

// @negative — migration descendante puis montante : le schéma (colonnes, contraintes, droits)
// revient à l'identique ; descendre retire bien les tables.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn migration_descendante_puis_montante() {
    let admin = pool("KZ_PG_ADMIN").await;
    let avant = instantane(&admin).await;
    assert!(
        avant
            .iter()
            .any(|l| l == "kongruenz_app:audit_entrees:INSERT")
    );
    assert!(
        !avant
            .iter()
            .any(|l| l.starts_with("kongruenz_app:") && l.ends_with(":UPDATE"))
    );
    admin
        .execute(MIGRATION_0002_DESCENDANTE)
        .await
        .expect("descente 0002");
    admin
        .execute(MIGRATION_0001_DESCENDANTE)
        .await
        .expect("descente");
    let absente: Option<String> = sqlx::query_scalar("SELECT to_regclass('audit_entrees')::text")
        .fetch_one(&admin)
        .await
        .expect("regclass");
    assert_eq!(absente, None);
    admin
        .execute(MIGRATION_0001_MONTANTE)
        .await
        .expect("montée");
    admin
        .execute(MIGRATION_0002_MONTANTE)
        .await
        .expect("montée 0002");
    assert_eq!(instantane(&admin).await, avant);
}

// @happy @edge — story 4.5b : chaque ajout rend sa séquence globale, croissante ; la lecture
// ordonnée rend les entrées après une séquence, bornée, dans l'ordre ; la séquence ne s'écrit
// pas (colonne d'identité) et le rôle applicatif n'a besoin d'aucun droit sur elle.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn sequence_globale_et_lecture_ordonnee() {
    let m = magasin().await;
    let s = SignataireLocal::new("local-essai").expect("signataire");
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let mut rangs = Vec::new();
    let mut precedentes: [Option<kongruenz_kernel::audit::EntreeAudit>; 2] = [None, None];
    for (i, agregat) in [a, b, a].into_iter().enumerate() {
        let k = usize::from(agregat == b);
        let v = precedentes[k].as_ref().map_or(1, |e| e.version().0 + 1);
        let e = sceller(
            precedentes[k].as_ref(),
            enveloppe(agregat, v),
            &Proposee {
                zeta: u32::try_from(i).unwrap(),
                alpha: "fictif".to_owned(),
            },
            &s,
        )
        .await
        .expect("scellé");
        let traite = MessageTraite {
            message_id: e.enveloppe.message_id(),
            resultat: b"{}".to_vec(),
        };
        rangs.push(m.ajouter_rang(e.clone(), traite).await.expect("ajout"));
        precedentes[k] = Some(e);
    }
    assert!(rangs.windows(2).all(|w| w[0] < w[1]), "{rangs:?}");
    let lus = m.lire_depuis(rangs[0], 2).await.expect("lecture");
    assert_eq!(
        lus.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
        rangs[1..].to_vec()
    );
    assert_eq!(lus[0].1.flux().aggregate_id, b);
    assert_eq!(lus[1].1.flux().aggregate_id, a);
    assert!(m.lire_depuis(rangs[2], 10).await.expect("fin").is_empty());
    // La séquence ne s'écrit pas, même par le rôle applicatif.
    let app = pool("KZ_PG_APP").await;
    let refus = sqlx::query("UPDATE audit_entrees SET sequence = 1 WHERE false")
        .execute(&app)
        .await;
    assert!(refus.is_err());
}
