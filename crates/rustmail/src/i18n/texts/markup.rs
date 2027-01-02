use chrono::{DateTime, Utc};
use regex::{Captures, Regex};
use std::sync::LazyLock;

static ESCAPE_CODE_OR_BOLD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\.|`[^`]*`|\*\*").expect("valid pattern"));

pub fn bold(name: &str) -> String {
    let mut escaped = String::with_capacity(name.len());
    for character in name.chars() {
        if matches!(character, '\\' | '*' | '_' | '~' | '`' | '|' | '[' | '<') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    format!("**{escaped}**")
}

pub fn code(value: &str) -> String {
    format!("`{}`", value.replace('`', "'"))
}

pub fn alternatives(choices: &[&str], or: &str) -> String {
    let choices: Vec<String> = choices.iter().map(|choice| code(choice)).collect();
    match choices.split_last() {
        Some((last, others)) if !others.is_empty() => {
            format!("{} {or} {last}", others.join(", "))
        }
        _ => choices.concat(),
    }
}

pub fn numeric_date(date: &DateTime<Utc>) -> String {
    let timestamp = date.timestamp();
    format!("<t:{timestamp}:d> <t:{timestamp}:t>")
}

pub fn bold_sentence(sentence: &str) -> String {
    let without_bold = ESCAPE_CODE_OR_BOLD.replace_all(sentence, |found: &Captures| {
        if &found[0] == "**" {
            String::new()
        } else {
            found[0].to_string()
        }
    });
    format!("**{without_bold}**")
}
