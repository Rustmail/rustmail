use serde::{Deserialize, Serialize};
use std::str::FromStr;
use strum::{EnumIter, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, EnumIter)]
pub enum Language {
    #[default]
    English,
    French,
}

impl Language {
    pub fn code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
        }
    }

    pub fn plural_form(&self, count: i64) -> PluralForm {
        let singular = match self {
            Language::English => count == 1,
            Language::French => count <= 1,
        };
        if singular {
            PluralForm::One
        } else {
            PluralForm::Other
        }
    }
}

impl FromStr for Language {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.to_lowercase().as_str() {
            "en" | "english" | "eng" => Ok(Language::English),
            "fr" | "french" | "français" | "francais" => Ok(Language::French),
            _ => {
                let offered: Vec<_> = Language::iter().map(|language| language.code()).collect();
                Err(format!(
                    "Language '{name}' is not available, use one of: {}",
                    offered.join(", ")
                ))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PluralForm {
    One,
    Other,
}

impl PluralForm {
    pub fn as_str(&self) -> &'static str {
        match self {
            PluralForm::One => "one",
            PluralForm::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LanguagePreferences {
    pub primary: Language,
    pub timezone: Option<String>,
    pub date_format: Option<String>,
    pub time_format: Option<String>,
}
