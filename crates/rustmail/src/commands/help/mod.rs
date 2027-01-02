pub mod args;
pub mod explanation;

#[cfg(test)]
mod tests;

pub use args::*;
pub use explanation::*;

use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use serenity::all::{CommandOptionType, CreateCommand, CreateCommandOption};

pub struct HelpCommand {
    pub catalog: CommandCatalog,
}

impl Command for HelpCommand {
    type Args = HelpArgs;

    fn name(&self) -> &'static str {
        "help"
    }

    fn usages(&self) -> Vec<DescribedUsage> {
        vec![HELP.described(Text::ExplainsCommands)]
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "command descriptions become Texts in #656"
    )]
    async fn slash_definitions(&self, config: &Config) -> Vec<CreateCommand> {
        let translate =
            async |key| get_translated_message(config, key, None, None, None, None).await;

        vec![
            CreateCommand::new("help")
                .description(translate("slash_command.help_command_description").await)
                .add_option(
                    CreateCommandOption::new(
                        CommandOptionType::String,
                        "command",
                        translate("slash_command.help_command_argument_desc").await,
                    )
                    .required(false),
                ),
        ]
    }

    fn parse_text(&self, args: &str) -> ModmailResult<HelpArgs> {
        parse_help_text(args)
    }

    fn parse_slash(&self, options: &SlashOptions) -> ModmailResult<HelpArgs> {
        parse_help_slash(options)
    }

    async fn run(
        &self,
        args: HelpArgs,
        invocation: &Invocation,
        config: &Config,
    ) -> ModmailResult<()> {
        let surface = invocation.surface(config);
        let content = match args.command {
            Some(name) => self
                .explanation_of(&name, surface, config)
                .ok_or(ModmailError::Command(CommandError::UnknownCommand(name)))?,
            None => self.command_list(&surface, config.language.get_default_language()),
        };
        invocation
            .reply(MessageBuilder::system_message(invocation.ctx(), config).content(content))
            .await?;
        Ok(())
    }
}

impl HelpCommand {
    fn command_list(&self, surface: &Surface, language: Language) -> String {
        let write = |text: Text| text.in_language(language);
        let mut names = self.catalog.names();
        names.push("help");
        names.sort_unstable();
        let names: Vec<String> = names.iter().map(|name| format!("- **{name}**")).collect();

        [
            format!("## {}", write(Text::Commands)),
            write(Text::SameNameOnBothSurfaces),
            write(Text::ExplainOneCommand {
                command: HELP.example_on(surface, language),
            }),
            names.join("\n"),
        ]
        .join("\n\n")
    }

    fn explanation_of(&self, name: &str, asked_on: Surface, config: &Config) -> Option<String> {
        if name == Command::name(self) {
            return Some(Explanation::new(self, asked_on, config).written());
        }
        let command = self.catalog.find(name)?;
        Some(Explanation::new(command.as_ref(), asked_on, config).written())
    }
}
