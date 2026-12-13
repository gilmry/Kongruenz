//! Adaptateur PostgreSQL du noyau Kongruenz (story 1.7, ADR-011 § 3).
//!
//! [`MagasinAuditPostgres`] tient les ports [`MagasinAudit`], [`LectureAudit`] et
//! [`MessagesTraites`] :
//! - `audit_entrees` est en ajout seul : le rôle applicatif n'a que `SELECT` et `INSERT` ;
//! - `UNIQUE(flux_type, flux_id, version)` et `UNIQUE(message_id)` arbitrent la concurrence ;
//! - l'entrée et le message traité sont écrits dans **une** transaction.
//!
//! Les octets sont gardés tels quels (`BYTEA`, jamais `JSONB` qui réécrit) : l'enveloppe en JSON,
//! la charge fermée, les hachages et la signature. Une relecture rend donc une entrée égale à
//! celle qui a été écrite, que [`kongruenz_kernel::audit::verifier_chaine`] juge à l'identique.
//!
//! Le schéma (`migrations/0001_audit.*.sql`, `0002_sequence.*.sql`) est **proposé** (A-9) : il
//! n'est appliqué qu'à des bases de test éphémères et à la base de l'OS de la grappe de dev
//! (données fictives, réversible ; attente-4.5 E-7), jamais à une base de production.

use async_trait::async_trait;
use kongruenz_kernel::audit::{CleId, EntreeAudit, SignatureEntree};
use kongruenz_kernel::enveloppe::{Enveloppe, MessageId};
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::faits::{
    ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Migration montante 0001 (tables, contraintes, droits du rôle applicatif).
pub const MIGRATION_0001_MONTANTE: &str = include_str!("../migrations/0001_audit.up.sql");
/// Migration descendante 0001.
pub const MIGRATION_0001_DESCENDANTE: &str = include_str!("../migrations/0001_audit.down.sql");
/// Migration montante 0002 (séquence globale des entrées, story 4.5b).
pub const MIGRATION_0002_MONTANTE: &str = include_str!("../migrations/0002_sequence.up.sql");
/// Migration descendante 0002.
pub const MIGRATION_0002_DESCENDANTE: &str = include_str!("../migrations/0002_sequence.down.sql");

/// Une ligne de `audit_entrees`, telle que stockée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneAudit {
    pub flux_type: String,
    pub flux_id: Uuid,
    pub version: i64,
    pub message_id: Uuid,
    pub enveloppe: Vec<u8>,
    pub charge: Vec<u8>,
    pub hash_charge: Vec<u8>,
    pub hash_precedent: Vec<u8>,
    pub hash_entree: Vec<u8>,
    pub cle_id: String,
    pub signature: Vec<u8>,
}

fn hash(octets: Vec<u8>) -> Result<Hash32, ErreurMagasin> {
    <[u8; 32]>::try_from(octets)
        .map(Hash32)
        .map_err(|_| ErreurMagasin::Illisible)
}

impl LigneAudit {
    /// La ligne d'une entrée.
    ///
    /// # Errors
    /// [`ErreurMagasin::Illisible`] si l'enveloppe ne se sérialise pas ou si la version dépasse
    /// un `BIGINT`.
    pub fn depuis_entree(e: &EntreeAudit) -> Result<Self, ErreurMagasin> {
        let flux = e.flux();
        Ok(Self {
            flux_type: flux.aggregate_type,
            flux_id: flux.aggregate_id,
            version: i64::try_from(e.version().0).map_err(|_| ErreurMagasin::Illisible)?,
            message_id: e.enveloppe.message_id().0,
            enveloppe: serde_json::to_vec(&e.enveloppe).map_err(|_| ErreurMagasin::Illisible)?,
            charge: e.charge.clone(),
            hash_charge: e.hash_charge.0.to_vec(),
            hash_precedent: e.hash_precedent.0.to_vec(),
            hash_entree: e.hash_entree.0.to_vec(),
            cle_id: e.signature.cle_id.as_str().to_owned(),
            signature: e.signature.octets.clone(),
        })
    }

    /// L'entrée d'une ligne relue. Les colonnes d'index doivent redire l'enveloppe.
    ///
    /// # Errors
    /// [`ErreurMagasin::Illisible`] : enveloppe hors forme, hachage qui n'a pas 32 octets,
    /// identifiant de clé hors forme, colonnes d'index qui contredisent l'enveloppe.
    pub fn en_entree(self) -> Result<EntreeAudit, ErreurMagasin> {
        let enveloppe: Enveloppe =
            serde_json::from_slice(&self.enveloppe).map_err(|_| ErreurMagasin::Illisible)?;
        let entree = EntreeAudit {
            enveloppe,
            charge: self.charge,
            hash_charge: hash(self.hash_charge)?,
            hash_precedent: hash(self.hash_precedent)?,
            hash_entree: hash(self.hash_entree)?,
            signature: SignatureEntree {
                cle_id: CleId::try_from(self.cle_id).map_err(|_| ErreurMagasin::Illisible)?,
                octets: self.signature,
            },
        };
        let flux = entree.flux();
        let coherente = flux.aggregate_type == self.flux_type
            && flux.aggregate_id == self.flux_id
            && i64::try_from(entree.version().0).ok() == Some(self.version)
            && entree.enveloppe.message_id().0 == self.message_id;
        if coherente {
            Ok(entree)
        } else {
            Err(ErreurMagasin::Illisible)
        }
    }
}

/// Classe une erreur de la base par son code SQLSTATE et le nom de sa contrainte.
///
/// Seule une violation d'unicité (`23505`) sur une contrainte connue est un refus ; tout le
/// reste (droit refusé, connexion perdue…) est une indisponibilité.
#[must_use]
pub fn classer(code: Option<&str>, contrainte: Option<&str>, recue: Version) -> ErreurMagasin {
    match (code, contrainte) {
        (Some("23505"), Some("audit_entrees_flux_version")) => ErreurMagasin::ConflitDeVersion {
            attendue: recue.next(),
            recue,
        },
        (Some("23505"), Some("messages_traites_message" | "audit_entrees_message")) => {
            ErreurMagasin::DejaTraite
        }
        _ => ErreurMagasin::Indisponible,
    }
}

fn erreur(e: &sqlx::Error, recue: Version) -> ErreurMagasin {
    match e {
        sqlx::Error::Database(d) => classer(d.code().as_deref(), d.constraint(), recue),
        _ => ErreurMagasin::Indisponible,
    }
}

#[allow(clippy::needless_pass_by_value)]
fn indisponible<E>(_: E) -> ErreurMagasin {
    ErreurMagasin::Indisponible
}

/// Magasin d'audit sur PostgreSQL, connecté sous le rôle applicatif.
#[derive(Debug, Clone)]
pub struct MagasinAuditPostgres {
    pool: PgPool,
}

impl MagasinAuditPostgres {
    /// Un magasin sur ce pool (rôle applicatif : `SELECT` et `INSERT` seulement).
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Un magasin dont les connexions s'ouvrent à la demande (le binaire démarre même si la
    /// base ne répond pas encore ; `/pret` le dit), chaque attente de connexion bornée à 5 s.
    ///
    /// # Errors
    /// [`ErreurMagasin::Indisponible`] si l'adresse est hors forme. L'erreur ne porte pas
    /// l'adresse (elle contient un mot de passe).
    pub fn paresseux(url: &str) -> Result<Self, ErreurMagasin> {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(std::time::Duration::from_secs(5))
            .connect_lazy(url)
            .map(Self::new)
            .map_err(indisponible)
    }

    /// Vrai si la base répond à une requête triviale.
    pub async fn joignable(&self) -> bool {
        sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .is_ok()
    }
}

const COLONNES: &str = "flux_type, flux_id, version, message_id, enveloppe, charge, hash_charge, \
                        hash_precedent, hash_entree, cle_id, signature";

#[async_trait]
impl LectureAudit for MagasinAuditPostgres {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        let lignes = sqlx::query(&format!(
            "SELECT {COLONNES} FROM audit_entrees \
             WHERE flux_type = $1 AND flux_id = $2 ORDER BY version"
        ))
        .bind(&flux.aggregate_type)
        .bind(flux.aggregate_id)
        .fetch_all(&self.pool)
        .await
        .map_err(indisponible)?;
        lignes.iter().map(|l| ligne(l)?.en_entree()).collect()
    }
}

/// Une ligne lue de `audit_entrees` (colonnes [`COLONNES`]).
fn ligne(l: &sqlx::postgres::PgRow) -> Result<LigneAudit, ErreurMagasin> {
    Ok(LigneAudit {
        flux_type: l.try_get("flux_type").map_err(indisponible)?,
        flux_id: l.try_get("flux_id").map_err(indisponible)?,
        version: l.try_get("version").map_err(indisponible)?,
        message_id: l.try_get("message_id").map_err(indisponible)?,
        enveloppe: l.try_get("enveloppe").map_err(indisponible)?,
        charge: l.try_get("charge").map_err(indisponible)?,
        hash_charge: l.try_get("hash_charge").map_err(indisponible)?,
        hash_precedent: l.try_get("hash_precedent").map_err(indisponible)?,
        hash_entree: l.try_get("hash_entree").map_err(indisponible)?,
        cle_id: l.try_get("cle_id").map_err(indisponible)?,
        signature: l.try_get("signature").map_err(indisponible)?,
    })
}

impl MagasinAuditPostgres {
    /// Au plus `limite` entrées de séquence strictement supérieure à `apres`, dans l'ordre des
    /// séquences (migration 0002) : la lecture de la vue.
    ///
    /// # Errors
    /// [`ErreurMagasin::Indisponible`] ; [`ErreurMagasin::Illisible`] pour une ligne hors forme.
    pub async fn lire_depuis(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurMagasin> {
        let apres = i64::try_from(apres).map_err(|_| ErreurMagasin::Illisible)?;
        let limite = i64::try_from(limite).map_err(|_| ErreurMagasin::Illisible)?;
        let lignes = sqlx::query(&format!(
            "SELECT sequence, {COLONNES} FROM audit_entrees \
             WHERE sequence > $1 ORDER BY sequence LIMIT $2"
        ))
        .bind(apres)
        .bind(limite)
        .fetch_all(&self.pool)
        .await
        .map_err(indisponible)?;
        lignes
            .iter()
            .map(|l| {
                let sequence: i64 = l.try_get("sequence").map_err(indisponible)?;
                let sequence = u64::try_from(sequence).map_err(|_| ErreurMagasin::Illisible)?;
                Ok((sequence, ligne(l)?.en_entree()?))
            })
            .collect()
    }

    /// Ajoute `entree` et marque `traite` dans une transaction, comme [`MagasinAudit::ajouter`],
    /// et rend la séquence globale de l'entrée (migration 0002).
    ///
    /// # Errors
    /// Comme [`MagasinAudit::ajouter`].
    pub async fn ajouter_rang(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurMagasin> {
        let recue = entree.version();
        let l = LigneAudit::depuis_entree(&entree)?;
        let mut tx = self.pool.begin().await.map_err(indisponible)?;
        let derniere: Option<i64> = sqlx::query_scalar(
            "SELECT max(version) FROM audit_entrees WHERE flux_type = $1 AND flux_id = $2",
        )
        .bind(&l.flux_type)
        .bind(l.flux_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(indisponible)?;
        let attendue =
            Version(u64::try_from(derniere.unwrap_or(0)).map_err(|_| ErreurMagasin::Illisible)?)
                .next();
        if recue != attendue {
            return Err(ErreurMagasin::ConflitDeVersion { attendue, recue });
        }
        sqlx::query("INSERT INTO messages_traites (message_id, resultat) VALUES ($1, $2)")
            .bind(traite.message_id.0)
            .bind(&traite.resultat)
            .execute(&mut *tx)
            .await
            .map_err(|e| erreur(&e, recue))?;
        let sequence: i64 = sqlx::query_scalar(&format!(
            "INSERT INTO audit_entrees ({COLONNES}) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING sequence"
        ))
        .bind(&l.flux_type)
        .bind(l.flux_id)
        .bind(l.version)
        .bind(l.message_id)
        .bind(&l.enveloppe)
        .bind(&l.charge)
        .bind(&l.hash_charge)
        .bind(&l.hash_precedent)
        .bind(&l.hash_entree)
        .bind(&l.cle_id)
        .bind(&l.signature)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| erreur(&e, recue))?;
        tx.commit().await.map_err(|e| erreur(&e, recue))?;
        u64::try_from(sequence).map_err(|_| ErreurMagasin::Illisible)
    }
}

#[async_trait]
impl MessagesTraites for MagasinAuditPostgres {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        sqlx::query_scalar::<_, Vec<u8>>(
            "SELECT resultat FROM messages_traites WHERE message_id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(indisponible)
    }

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        sqlx::query("INSERT INTO messages_traites (message_id, resultat) VALUES ($1, $2)")
            .bind(traite.message_id.0)
            .bind(traite.resultat)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(|e| erreur(&e, Version::INITIAL))
    }
}

#[async_trait]
impl MagasinAudit for MagasinAuditPostgres {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        self.ajouter_rang(entree, traite).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use kongruenz_kernel::audit::{RaisonRupture, sceller, verifier_entree};
    use kongruenz_kernel::enveloppe::{
        ActeurId, JetonId, NatureActeur, NomType, Role, Segment, TraceId, TypeMessage, Vocabulaire,
    };
    use kongruenz_kernel::time::OccurredAt;
    use kongruenz_kernel::vocabulaire::Charge;
    use kongruenz_memoire::SignataireLocal;
    use serde::{Deserialize, Serialize};
    use std::num::NonZeroU64;

    /// Clés volontairement hors de l'ordre alphabétique.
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

    async fn entree(s: &SignataireLocal) -> EntreeAudit {
        let e = Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(TypeMessage::new(
                Segment::try_from("associe").unwrap(),
                Segment::try_from("rfc").unwrap(),
                NomType::try_from("Proposee").unwrap(),
                NonZeroU64::MIN,
            ))
            .vocabulaire(Vocabulaire::AdconEvenement)
            .survenu_le(OccurredAt(
                Utc.timestamp_nanos(1_797_000_000_123_456_789)
                    .with_timezone(&Utc),
            ))
            .agregat_id(Uuid::now_v7())
            .agregat_version(Version(1))
            .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
            .cause(MessageId(Uuid::from_u128(1)))
            .construire()
            .unwrap();
        let c = Proposee {
            zeta: 7,
            alpha: "é".into(),
        };
        sceller(None, e, &c, s).await.unwrap()
    }

    // @happy — une entrée (date à la nanoseconde, charge aux clés non triées) fait l'aller et
    // retour par sa ligne à l'identique, et se vérifie encore.
    #[tokio::test]
    async fn ligne_aller_retour_fidele() {
        let s = SignataireLocal::new("essai").unwrap();
        let e = entree(&s).await;
        let relue = LigneAudit::depuis_entree(&e).unwrap().en_entree().unwrap();
        assert_eq!(relue, e);
        assert_eq!(verifier_entree(&relue, &s.trousseau()), Ok(()));
    }

    // @negative — une ligne cassée ne se relit pas : hachage tronqué, enveloppe illisible, clé
    // hors forme, colonnes d'index qui contredisent l'enveloppe.
    #[tokio::test]
    async fn ligne_cassee_illisible() {
        let s = SignataireLocal::new("essai").unwrap();
        let l = LigneAudit::depuis_entree(&entree(&s).await).unwrap();
        let casses: [fn(&mut LigneAudit); 7] = [
            |l| l.hash_entree.truncate(31),
            |l| l.hash_charge.push(0),
            |l| l.enveloppe = b"{}".to_vec(),
            |l| l.cle_id = String::new(),
            |l| l.version += 1,
            |l| l.flux_id = Uuid::nil(),
            |l| l.message_id = Uuid::nil(),
        ];
        for casse in casses {
            let mut c = l.clone();
            casse(&mut c);
            assert_eq!(c.en_entree(), Err(ErreurMagasin::Illisible));
        }
        let mut f = l;
        f.charge = b"{}".to_vec();
        let relue = f.en_entree().unwrap();
        assert_eq!(
            verifier_entree(&relue, &s.trousseau()),
            Err(RaisonRupture::Charge),
            "une charge retouchée se relit, puis la vérification la refuse"
        );
    }

    // @edge — le classement des erreurs de la base : seules les unicités connues sont des refus.
    #[test]
    fn classement_des_erreurs() {
        let v = Version(2);
        assert_eq!(
            classer(Some("23505"), Some("audit_entrees_flux_version"), v),
            ErreurMagasin::ConflitDeVersion {
                attendue: Version(3),
                recue: v
            }
        );
        assert_eq!(
            classer(Some("23505"), Some("messages_traites_message"), v),
            ErreurMagasin::DejaTraite
        );
        assert_eq!(
            classer(Some("23505"), Some("audit_entrees_message"), v),
            ErreurMagasin::DejaTraite
        );
        for (code, contrainte) in [
            (Some("23505"), Some("autre")),
            (Some("23505"), None),
            (Some("42501"), None),
            (Some("23514"), Some("audit_entrees_flux_version")),
            (None, None),
        ] {
            assert_eq!(classer(code, contrainte, v), ErreurMagasin::Indisponible);
        }
    }
}
