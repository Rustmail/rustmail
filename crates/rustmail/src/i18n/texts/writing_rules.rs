use regex::Regex;

struct LanguageFile {
    name: &'static str,
    source: &'static str,
    forbidden_words: &'static str,
}

const ENGLISH: LanguageFile = LanguageFile {
    name: "english.rs",
    source: include_str!("english.rs"),
    forbidden_words: "threads?|successful(ly)?",
};

const FRENCH: LanguageFile = LanguageFile {
    name: "french.rs",
    source: include_str!("french.rs"),
    forbidden_words: "threads?|succès|tu|te|toi|ton|ta|tes",
};

const TYPED_OUT_COMMAND: &str = r"(^|[^\w<])[!/][a-z]";
const EXCLAMATION_MARK: &str = "!";
const LONGEST_LINE_RUSTFMT_HANDLES: usize = 100;
const SKIPPED_VALUE: &str = r"\.\.\s*[})]|\b_\s*=>|:\s*_\b";

fn found(pattern: &str, text: &str) -> bool {
    Regex::new(pattern).expect("pattern").is_match(text)
}

fn string_literals() -> Regex {
    Regex::new(r#"(?s)"((?:[^"\\]|\\.)*)""#).expect("pattern")
}

impl LanguageFile {
    fn problem_in(&self, text: &str) -> Option<&'static str> {
        if found(TYPED_OUT_COMMAND, text) {
            Some("typed-out command")
        } else if found(EXCLAMATION_MARK, text) {
            Some("exclamation mark")
        } else if found(&format!(r"(?i)\b({})\b", self.forbidden_words), text) {
            Some("forbidden word")
        } else {
            None
        }
    }

    fn problems(&self) -> Vec<String> {
        string_literals()
            .captures_iter(self.source)
            .filter_map(|literal| {
                let problem = self.problem_in(&literal[1])?;
                Some(format!("{}: {problem} in {}", self.name, &literal[0]))
            })
            .collect()
    }
}

fn skips_a_value(source: &str) -> bool {
    found(
        SKIPPED_VALUE,
        &string_literals().replace_all(source, "text"),
    )
}

#[test]
fn language_files_follow_the_writing_rules() {
    assert_eq!(ENGLISH.problems(), Vec::<String>::new());
    assert_eq!(FRENCH.problems(), Vec::<String>::new());
}

#[test]
fn language_files_stay_narrow_enough_for_rustfmt_to_format_them() {
    for LanguageFile { name, source, .. } in [ENGLISH, FRENCH] {
        let too_long = |line: &&str| line.chars().count() > LONGEST_LINE_RUSTFMT_HANDLES;
        let too_long: Vec<&str> = source.lines().filter(too_long).collect();
        assert!(too_long.is_empty(), "{name}: {too_long:#?}");
    }
}

#[test]
fn language_files_use_every_value_of_every_text() {
    assert!(!skips_a_value(ENGLISH.source));
    assert!(!skips_a_value(FRENCH.source));
}

#[test]
fn a_pattern_that_hides_a_value_or_a_text_skips_it() {
    for pattern in [
        "Text::Example { .. } => write(),",
        "Text::RoleMembersAdded { added, .. } => write(added),",
        "Text::Example { example: _ } => write(),",
        "_ => write(),",
    ] {
        assert!(skips_a_value(pattern), "{pattern}");
    }
    assert!(!skips_a_value(
        r#"Text::Example { example } => write("{..}", example),"#
    ));
}

#[test]
fn a_typed_out_command_is_a_problem_on_both_surfaces() {
    for text in ["Cancel it with `!close -c`.", "/close cancel:true", "(!c)"] {
        assert_eq!(ENGLISH.problem_in(text), Some("typed-out command"));
    }
    assert_eq!(
        ENGLISH.problem_in("Cancel it with {command} and/or wait"),
        None
    );
    assert_eq!(ENGLISH.problem_in("<t:{timestamp}:d>"), None);
}

#[test]
fn words_outside_the_glossary_are_a_problem() {
    assert_eq!(ENGLISH.problem_in("Thread closed."), Some("forbidden word"));
    assert_eq!(
        ENGLISH.problem_in("Ticket successfully closed."),
        Some("forbidden word")
    );
    assert_eq!(
        FRENCH.problem_in("Ticket fermé avec succès."),
        Some("forbidden word")
    );
    assert_eq!(
        FRENCH.problem_in("Ferme ton ticket."),
        Some("forbidden word")
    );
    assert_eq!(FRENCH.problem_in("Votre ticket est fermé."), None);
}

#[test]
fn an_exclamation_mark_is_a_problem() {
    assert_eq!(ENGLISH.problem_in("Done!"), Some("exclamation mark"));
}
