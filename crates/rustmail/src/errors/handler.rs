use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use serenity::all::UserId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug)]
pub struct ErrorHandler {
    dictionary_manager: Arc<RwLock<DictionaryManager>>,
    user_languages: Arc<RwLock<HashMap<UserId, LanguagePreferences>>>,
    guild_languages: Arc<RwLock<HashMap<u64, Language>>>,
    default_language: Language,
}

impl ErrorHandler {
    pub fn new() -> Self {
        Self {
            dictionary_manager: Arc::new(RwLock::new(DictionaryManager::new())),
            user_languages: Arc::new(RwLock::new(HashMap::new())),
            guild_languages: Arc::new(RwLock::new(HashMap::new())),
            default_language: Language::English,
        }
    }

    pub fn with_language(default_language: Language) -> Self {
        Self {
            default_language,
            ..Self::new()
        }
    }

    pub async fn get_user_language(&self, user_id: UserId, guild_id: Option<u64>) -> Language {
        if let Some(prefs) = self.user_languages.read().await.get(&user_id) {
            return prefs.primary;
        }

        if let Some(guild_id) = guild_id
            && let Some(lang) = self.guild_languages.read().await.get(&guild_id)
        {
            return *lang;
        }

        self.default_language
    }

    pub async fn get_dictionary_message(
        &self,
        language: Language,
        key: &str,
        params: Option<&HashMap<String, String>>,
        count: Option<i64>,
    ) -> String {
        let dict_manager = self.dictionary_manager.read().await;
        dict_manager.get_message(language, key, params, count)
    }
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}
