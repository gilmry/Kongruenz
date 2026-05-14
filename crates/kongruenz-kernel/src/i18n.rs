//! Internationalisation — `Language` et `TranslationKey`.
//!
//! Pattern remonté depuis l'ancêtre KoproGo (`backend/src/domain/i18n.rs`)
//! où il vivait à tort dans le `domain/`. Dans Kongruenz, c'est une
//! préoccupation **transverse** : un type pivot dans le kernel, des
//! catalogues de traduction par module.

use serde::{Deserialize, Serialize};

/// Langues supportées par l'écosystème Kongruenz.
///
/// Lignée canonique : Koprogo (FR, NL, EN, DE pour la copropriété belge
/// multilingue, AR pour BANKO/Tunisie).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Fr,
    Nl,
    En,
    De,
    Ar,
}

impl Language {
    /// Code ISO 639-1 à 2 lettres.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::Nl => "nl",
            Self::En => "en",
            Self::De => "de",
            Self::Ar => "ar",
        }
    }

    /// Langue par défaut de l'écosystème.
    pub const DEFAULT: Self = Self::Fr;
}

impl Default for Language {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Clé de traduction.
///
/// Format conseillé : `<module>.<concept>.<key>`,
/// par exemple `"koprogo.meeting.quorum_not_reached"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TranslationKey(pub String);

impl TranslationKey {
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_codes_are_correct() {
        assert_eq!(Language::Fr.code(), "fr");
        assert_eq!(Language::Nl.code(), "nl");
        assert_eq!(Language::Ar.code(), "ar");
    }

    #[test]
    fn default_is_french() {
        assert_eq!(Language::default(), Language::Fr);
    }
}
