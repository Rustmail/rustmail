use chrono::{DateTime, Utc};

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

pub fn numeric_date(date: &DateTime<Utc>) -> String {
    let timestamp = date.timestamp();
    format!("<t:{timestamp}:d> <t:{timestamp}:t>")
}
