//! Langue de l'app : anglais d'office, français ou espagnol au choix dans les réglages.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Fr,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        self.pick("en", "fr", "es")
    }
    pub fn pick(self, en: &'static str, fr: &'static str, es: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Fr => fr,
            Self::Es => es,
        }
    }
}
