//! Types d'erreur du kernel.

use thiserror::Error;

/// Erreur générique du kernel.
///
/// Les bounded contexts définissent leurs propres types d'erreur métier ;
/// `KernelError` est réservé aux primitives transverses (validation de
/// `Money`, `EmailAddress`, sérialisation `EventEnvelope`, etc.).
#[derive(Debug, Error)]
pub enum KernelError {
    /// Validation d'un value object échouée.
    #[error("validation failed: {0}")]
    Validation(String),

    /// Sérialisation/désérialisation d'un événement ou d'une commande.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Le bus n'a pas trouvé de handler pour un message donné.
    #[error("no handler registered for: {0}")]
    NoHandler(&'static str),

    /// Concurrence optimiste : version attendue ≠ version courante (Event Sourcing).
    #[error("concurrency conflict on stream {stream}: expected v{expected}, got v{actual}")]
    Concurrency {
        stream: String,
        expected: u64,
        actual: u64,
    },

    /// Erreur d'infrastructure remontée par un adapter.
    #[error("infrastructure error: {0}")]
    Infrastructure(String),
}

/// Alias résultat du kernel.
pub type KernelResult<T> = core::result::Result<T, KernelError>;
