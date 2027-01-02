use yew::AttrValue;

pub const BOT_LANGUAGES: [(&str, &str); 2] = [("en", "English (en)"), ("fr", "Français (fr)")];

pub fn bot_language_options() -> Vec<(AttrValue, AttrValue)> {
    BOT_LANGUAGES
        .iter()
        .map(|(code, name)| (AttrValue::from(*code), AttrValue::from(*name)))
        .collect()
}
