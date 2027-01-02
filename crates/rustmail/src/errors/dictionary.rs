use crate::prelude::i18n::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use strum::IntoEnumIterator;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDictionary {
    pub language: Language,
    pub messages: HashMap<String, DictionaryMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictionaryMessage {
    pub default: String,
    pub plurals: Option<HashMap<String, String>>,
    pub description: Option<String>,
    pub help: Option<String>,
}

impl DictionaryMessage {
    pub fn new(message: &str) -> Self {
        Self {
            default: message.to_string(),
            plurals: None,
            description: None,
            help: None,
        }
    }

    pub fn with_description(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    pub fn with_help(mut self, help: &str) -> Self {
        self.help = Some(help.to_string());
        self
    }

    pub fn get_message(&self, count: Option<i64>, language: Language) -> &str {
        if let (Some(count), Some(plurals)) = (count, &self.plurals) {
            let plural_form = language.plural_form(count);
            if let Some(plural_msg) = plurals.get(plural_form.as_str()) {
                return plural_msg;
            }
        }
        &self.default
    }
}

impl ErrorDictionary {
    pub fn new(language: Language) -> Self {
        let mut dictionary = Self {
            language,
            messages: HashMap::new(),
        };
        dictionary.load_default_messages();
        dictionary
    }

    pub fn get_message(&self, key: &str) -> Option<&DictionaryMessage> {
        self.messages.get(key)
    }

    pub fn get_formatted_message(
        &self,
        key: &str,
        params: Option<&HashMap<String, String>>,
        count: Option<i64>,
    ) -> String {
        if let Some(error_msg) = self.get_message(key) {
            let mut message = error_msg.get_message(count, self.language).to_string();

            if let Some(params) = params {
                for (param, value) in params {
                    message = message.replace(&format!("{{{}}}", param), value);
                }
            }

            message
        } else {
            format!("Unknown error: {}", key)
        }
    }

    fn load_default_messages(&mut self) {
        match self.language {
            Language::English => load_english_messages(self),
            Language::French => load_french_messages(self),
        }
    }
}

#[derive(Debug)]
pub struct DictionaryManager {
    dictionaries: HashMap<Language, ErrorDictionary>,
}

impl DictionaryManager {
    pub fn new() -> Self {
        let mut manager = Self {
            dictionaries: HashMap::new(),
        };

        for language in Language::iter() {
            manager.load_language(language);
        }

        manager
    }

    pub fn load_language(&mut self, language: Language) -> &mut Self {
        self.dictionaries
            .insert(language, ErrorDictionary::new(language));
        self
    }

    pub fn get_dictionary(&self, language: Language) -> Option<&ErrorDictionary> {
        self.dictionaries.get(&language)
    }

    pub fn get_message(
        &self,
        language: Language,
        key: &str,
        params: Option<&HashMap<String, String>>,
        count: Option<i64>,
    ) -> String {
        if let Some(dict) = self.get_dictionary(language)
            && dict.get_message(key).is_some()
        {
            return dict.get_formatted_message(key, params, count);
        }

        format!("Missing translation: {}", key)
    }
}

impl Default for DictionaryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn keys(language: Language) -> BTreeSet<String> {
        ErrorDictionary::new(language)
            .messages
            .into_keys()
            .collect()
    }

    #[test]
    fn every_text_exists_in_english_and_in_french() {
        assert_eq!(keys(Language::English), keys(Language::French));
    }
}
