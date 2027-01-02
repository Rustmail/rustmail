use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;

pub use Place::{Optional, OptionalInExample, Required};

pub const EXAMPLE_ID: &str = "123456789012345678";

#[derive(Debug)]
pub struct Argument {
    name: &'static str,
    expected: Text,
    example: Example,
    on_text: OnText,
}

#[derive(Debug)]
enum Example {
    Untranslated(&'static str),
    Translated(Text),
}

#[derive(Debug, Clone, Copy)]
enum OnText {
    Value,
    ValueAfterBar,
    Switch(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub enum Place {
    Required(&'static Argument),
    Optional(&'static Argument),
    OptionalInExample(&'static Argument),
}

#[derive(Debug)]
pub struct Usage {
    path: &'static str,
    arguments: &'static [Place],
    surfaces: Surfaces,
}

#[derive(Debug)]
pub struct DescribedUsage {
    pub usage: &'static Usage,
    pub purpose: Text,
}

#[derive(Debug, Clone)]
pub struct UsageError {
    pub usage: &'static Usage,
    pub headline: Text,
    pub expected: Text,
}

impl Argument {
    pub const fn new(name: &'static str, expected: Text, example: &'static str) -> Self {
        Self {
            name,
            expected,
            example: Example::Untranslated(example),
            on_text: OnText::Value,
        }
    }

    pub const fn in_words(name: &'static str, expected: Text, example: Text) -> Self {
        Self {
            name,
            expected,
            example: Example::Translated(example),
            on_text: OnText::Value,
        }
    }

    pub const fn switch(name: &'static str, word_on_text: &'static str, effect: Text) -> Self {
        Self {
            name,
            expected: effect,
            example: Example::Untranslated("true"),
            on_text: OnText::Switch(word_on_text),
        }
    }

    pub const fn after_bar_on_text(mut self) -> Self {
        self.on_text = OnText::ValueAfterBar;
        self
    }

    fn label(&self, surface: &Surface) -> String {
        match (surface, self.on_text) {
            (Surface::Slash, _) | (Surface::Text { .. }, OnText::Value) => self.name.to_string(),
            (Surface::Text { .. }, OnText::ValueAfterBar) => format!("| {}", self.name),
            (Surface::Text { .. }, OnText::Switch(word)) => word.to_string(),
        }
    }

    fn value(&self, language: Language) -> String {
        match &self.example {
            Example::Untranslated(value) => value.to_string(),
            Example::Translated(words) => words.in_language(language),
        }
    }

    fn example(&self, surface: &Surface, language: Language) -> String {
        let value = self.value(language);
        match (surface, self.on_text) {
            (Surface::Slash, _) => format!("{}:{value}", self.name),
            (Surface::Text { .. }, OnText::Value) => value,
            (Surface::Text { .. }, OnText::ValueAfterBar) => format!("| {value}"),
            (Surface::Text { .. }, OnText::Switch(word)) => word.to_string(),
        }
    }
}

impl Place {
    fn argument(&self) -> &'static Argument {
        match self {
            Required(argument) | Optional(argument) | OptionalInExample(argument) => argument,
        }
    }

    fn usage(&self, surface: &Surface) -> String {
        let label = self.argument().label(surface);
        match self {
            Required(_) => format!("<{label}>"),
            Optional(_) | OptionalInExample(_) => format!("[{label}]"),
        }
    }

    fn explanation(&self, surface: &Surface, language: Language) -> String {
        let argument = self.argument();
        let expected = match (self, argument.on_text) {
            (Optional(_), OnText::Value | OnText::ValueAfterBar) => Text::SuchAs {
                expected: Box::new(argument.expected.clone()),
                example: argument.value(language),
            },
            _ => argument.expected.clone(),
        };
        let label = match (surface, argument.on_text) {
            (Surface::Text { .. }, OnText::Switch(word)) => word,
            _ => argument.name,
        };
        let explained = Text::Explained {
            written: label.to_string(),
            meaning: Box::new(expected),
        };
        explained.in_language(language)
    }

    fn example(&self, surface: &Surface, language: Language) -> Option<String> {
        match self {
            Required(_) | OptionalInExample(_) => Some(self.argument().example(surface, language)),
            Optional(_) => None,
        }
    }
}

impl Usage {
    pub const fn new(path: &'static str, arguments: &'static [Place]) -> Self {
        Self {
            path,
            arguments,
            surfaces: Surfaces::Both,
        }
    }

    pub const fn only_on(mut self, surfaces: Surfaces) -> Self {
        self.surfaces = surfaces;
        self
    }

    pub const fn described(&'static self, purpose: Text) -> DescribedUsage {
        DescribedUsage {
            usage: self,
            purpose,
        }
    }

    pub fn is_on(&self, surface: &Surface) -> bool {
        self.surfaces.include(surface)
    }

    pub fn on(&self, surface: &Surface) -> String {
        let arguments = self.arguments.iter().map(|place| place.usage(surface));
        self.followed_by(arguments, surface)
    }

    pub fn example_on(&self, surface: &Surface, language: Language) -> String {
        let arguments = self.arguments.iter();
        let arguments = arguments.filter_map(|place| place.example(surface, language));
        self.followed_by(arguments, surface)
    }

    pub fn arguments_on(&self, surface: &Surface, language: Language) -> Vec<String> {
        let arguments = self.arguments.iter();
        arguments
            .map(|place| place.explanation(surface, language))
            .collect()
    }

    #[cfg(test)]
    pub fn example_with_every_argument_on(&self, surface: &Surface, language: Language) -> String {
        let arguments = self.arguments.iter();
        let arguments = arguments.map(|place| place.argument().example(surface, language));
        self.followed_by(arguments, surface)
    }

    fn followed_by(&self, arguments: impl Iterator<Item = String>, surface: &Surface) -> String {
        let command = [self.path.to_string()].into_iter().chain(arguments);
        surface.command(&command.collect::<Vec<_>>().join(" "))
    }

    pub fn given(&'static self, typed: &str, argument: &Argument) -> ModmailResult<String> {
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(self.missing(argument));
        }
        Ok(typed.to_string())
    }

    pub fn missing(&'static self, argument: &Argument) -> ModmailError {
        let name = argument.name.to_string();
        self.wrong(argument, Text::MissingArgument { name })
    }

    pub fn wrong(&'static self, argument: &Argument, headline: Text) -> ModmailError {
        self.error(headline, argument.expected.clone())
    }

    pub fn error(&'static self, headline: Text, expected: Text) -> ModmailError {
        ModmailError::Command(CommandError::WrongUsage(UsageError {
            usage: self,
            headline,
            expected,
        }))
    }
}
