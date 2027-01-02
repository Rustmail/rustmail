use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::i18n::*;

pub struct CommandHelp<'a> {
    command: &'a dyn DynCommand,
    surface: Surface,
    language: Language,
}

impl<'a> CommandHelp<'a> {
    pub fn new(command: &'a dyn DynCommand, asked_on: Surface, config: &Config) -> Self {
        Self {
            command,
            surface: match command.surfaces() {
                Surfaces::Both => asked_on,
                Surfaces::SlashOnly => Surface::Slash,
                Surfaces::TextOnly => Surface::text(config),
            },
            language: config.language.get_default_language(),
        }
    }

    pub fn written(&self) -> String {
        let name = format!("**{}**", self.command.name());
        let arguments = lines(self.arguments());
        let aliases = lines(self.aliases());
        let sections = match &self.usages()[..] {
            [only] => vec![name, self.only_form(only), arguments, aliases],
            several => {
                let forms = lines(several.iter().map(|form| self.form(form)));
                let example = lines(several.first().and_then(|form| self.example(form)));
                vec![name, forms, example, arguments, aliases]
            }
        };
        sections
            .into_iter()
            .filter(|section| !section.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    fn usages(&self) -> Vec<DescribedUsage> {
        let usages = self.command.usages().into_iter();
        usages
            .filter(|form| form.usage.is_on(&self.surface))
            .collect()
    }

    fn only_form(&self, form: &DescribedUsage) -> String {
        let usage = form.usage.on(&self.surface);
        let description = [
            form.purpose.in_language(self.language),
            Text::Usage { usage }.in_language(self.language),
        ];
        lines(description.into_iter().chain(self.example(form)))
    }

    fn form(&self, form: &DescribedUsage) -> String {
        let usage = form.usage.on(&self.surface);
        let explained = Text::Explained {
            written: usage,
            meaning: Box::new(form.purpose.clone()),
        };
        format!("- {}", explained.in_language(self.language))
    }

    fn example(&self, form: &DescribedUsage) -> Option<String> {
        let example = form.usage.example_on(&self.surface, self.language);
        let teaches_something = example != form.usage.on(&self.surface);
        teaches_something.then(|| Text::Example { example }.in_language(self.language))
    }

    fn arguments(&self) -> Vec<String> {
        let mut explained = Vec::new();
        for form in self.usages() {
            for argument in form.usage.arguments_on(&self.surface, self.language) {
                let argument = format!("- {argument}");
                if !explained.contains(&argument) {
                    explained.push(argument);
                }
            }
        }
        explained
    }

    fn aliases(&self) -> Vec<String> {
        if self.surface == Surface::Slash {
            return Vec::new();
        }
        let aliases = self.command.aliases().iter();
        aliases
            .map(|alias| {
                let command = self.surface.command(alias);
                Text::AlsoWritten { command }.in_language(self.language)
            })
            .collect()
    }
}

fn lines(lines: impl IntoIterator<Item = String>) -> String {
    lines.into_iter().collect::<Vec<_>>().join("\n")
}
