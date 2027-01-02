use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use serenity::all::CreateCommand;

static FORCE_CLOSE: Usage = Usage::new("force_close", &[]);

pub struct ForceCloseCommand;

impl Command for ForceCloseCommand {
    type Args = ();

    fn name(&self) -> &'static str {
        "force_close"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["fc"]
    }

    async fn doc(&self, config: &Config) -> String {
        get_translated_message(config, "help.force_close", None, None, None, None).await
    }

    fn usages(&self) -> Vec<DescribedUsage> {
        vec![FORCE_CLOSE.described(Text::DeletesALeftoverChannel)]
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "command descriptions become Texts in #656"
    )]
    async fn slash_definitions(&self, config: &Config) -> Vec<CreateCommand> {
        let description = get_translated_message(
            config,
            "slash_command.force_close_command_description",
            None,
            None,
            None,
            None,
        )
        .await;

        vec![CreateCommand::new("force_close").description(description)]
    }

    fn parse_text(&self, _args: &str) -> ModmailResult<()> {
        Ok(())
    }

    fn parse_slash(&self, _options: &SlashOptions) -> ModmailResult<()> {
        Ok(())
    }

    async fn run(&self, _args: (), invocation: &Invocation, config: &Config) -> ModmailResult<()> {
        let pool = config
            .db_pool
            .as_ref()
            .ok_or_else(database_connection_failed)?;
        let ctx = invocation.ctx();
        let channel_id = invocation.channel_id();

        if is_a_ticket_channel(channel_id, pool).await? {
            if !is_orphaned_thread_channel(channel_id, pool).await? {
                return Err(ModmailError::Thread(ThreadError::UserStillInServer));
            }
        } else {
            let category_id = channel_id
                .to_channel(ctx)
                .await?
                .guild()
                .and_then(|channel| channel.parent_id);
            if category_id.map(|id| id.get()) != Some(config.thread.inbox_category_id) {
                return Err(ModmailError::Thread(ThreadError::NotALeftoverChannel));
            }
        }

        channel_id.delete(ctx).await?;
        Ok(())
    }
}
