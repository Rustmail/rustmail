use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::notices::*;
use crate::prelude::utils::*;
use serenity::all::{ChannelId, CommandInteraction, Context, GuildId, Http, Message, User, UserId};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::time::sleep;

const DEFAULT_ERROR_LIFETIME_SECONDS: u64 = 30;

pub struct Invocation {
    ctx: Context,
    source: Source,
}

enum Source {
    Slash {
        command: Box<CommandInteraction>,
        ephemeral: bool,
        thinking: AtomicBool,
    },
    Text(Box<Message>),
}

#[allow(dead_code)]
impl Invocation {
    pub fn slash(ctx: Context, command: CommandInteraction, ephemeral: bool) -> Self {
        Self {
            ctx,
            source: Source::Slash {
                command: Box::new(command),
                ephemeral,
                thinking: AtomicBool::new(true),
            },
        }
    }

    pub fn text(ctx: Context, message: Message) -> Self {
        Self {
            ctx,
            source: Source::Text(Box::new(message)),
        }
    }

    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    pub fn user(&self) -> &User {
        match &self.source {
            Source::Slash { command, .. } => &command.user,
            Source::Text(message) => &message.author,
        }
    }

    pub fn user_id(&self) -> UserId {
        self.user().id
    }

    pub fn channel_id(&self) -> ChannelId {
        match &self.source {
            Source::Slash { command, .. } => command.channel_id,
            Source::Text(message) => message.channel_id,
        }
    }

    pub fn guild_id(&self) -> Option<GuildId> {
        match &self.source {
            Source::Slash { command, .. } => command.guild_id,
            Source::Text(message) => message.guild_id,
        }
    }

    pub fn message(&self) -> Option<&Message> {
        match &self.source {
            Source::Text(message) => Some(message),
            Source::Slash { .. } => None,
        }
    }

    pub fn interaction(&self) -> Option<&CommandInteraction> {
        match &self.source {
            Source::Slash { command, .. } => Some(command),
            Source::Text(_) => None,
        }
    }

    pub async fn reply(&self, builder: MessageBuilder<'_>) -> ModmailResult<Message> {
        self.post(builder, true).await
    }

    pub async fn reply_unrecorded(&self, builder: MessageBuilder<'_>) -> ModmailResult<Message> {
        self.post(builder, false).await
    }

    async fn post(&self, builder: MessageBuilder<'_>, record: bool) -> ModmailResult<Message> {
        match &self.source {
            Source::Slash {
                command,
                ephemeral,
                thinking,
            } => {
                let sent = builder
                    .ephemeral(*ephemeral)
                    .send_interaction_followup(command, record)
                    .await?;
                thinking.store(false, Ordering::Relaxed);
                Ok(sent)
            }
            Source::Text(message) => builder.to_channel(message.channel_id).send(record).await,
        }
    }

    pub async fn edit_reply(
        &self,
        reply: &mut Message,
        builder: MessageBuilder<'_>,
    ) -> ModmailResult<()> {
        match &self.source {
            Source::Slash { command, .. } => {
                let edit = builder.build_interaction_message_followup().await;
                *reply = command
                    .edit_followup(&self.ctx.http, reply.id, edit)
                    .await?;
            }
            Source::Text(_) => {
                let edit = builder.build_edit_message().await;
                reply.edit(&self.ctx.http, edit).await?;
            }
        }
        Ok(())
    }

    pub async fn reply_translated(
        &self,
        config: &Config,
        key: &str,
        params: Option<&HashMap<String, String>>,
    ) -> ModmailResult<Message> {
        let builder = MessageBuilder::system_message(&self.ctx, config)
            .translated_content(
                key,
                params,
                Some(self.user_id()),
                self.guild_id().map(|g| g.get()),
            )
            .await;
        self.reply(builder).await
    }

    pub async fn reply_error(&self, config: &Config, error: &ModmailError) {
        let notice = command_error_notice(error, &self.surface(config), config).await;
        match &self.source {
            Source::Slash {
                command,
                ephemeral,
                thinking,
            } => {
                let shows_public_thinking = thinking.swap(false, Ordering::Relaxed) && !ephemeral;
                if shows_public_thinking
                    && let Err(error) = command.delete_response(&self.ctx.http).await
                {
                    eprintln!("Failed to make room for a private answer: {error}");
                    return;
                }
                send_private_followup(&self.ctx.http, config, &command.token, &notice).await;
            }
            Source::Text(message) => {
                let sent = reply_to(&self.ctx.http, config, message, &notice).await;
                if let (Some(sent), Some(delay)) = (sent, lifetime_of(&notice, config)) {
                    delete_later(self.ctx.http.clone(), sent, delay);
                }
            }
        }
    }

    fn surface(&self, config: &Config) -> Surface {
        match &self.source {
            Source::Slash { .. } => Surface::Slash,
            Source::Text(_) => Surface::Text {
                prefix: config.command.prefix.clone(),
            },
        }
    }
}

fn lifetime_of(notice: &Notice, config: &Config) -> Option<Duration> {
    let settings = &config.error_handling;
    let explains_the_request = matches!(notice, Notice::Refusal { .. } | Notice::UsageError { .. });
    (settings.auto_delete_error_messages && explains_the_request).then(|| {
        Duration::from_secs(
            settings
                .error_message_ttl
                .unwrap_or(DEFAULT_ERROR_LIFETIME_SECONDS),
        )
    })
}

fn delete_later(http: Arc<Http>, message: Message, delay: Duration) {
    tokio::spawn(async move {
        sleep(delay).await;
        if let Err(error) = message.delete(&http).await {
            eprintln!("Failed to delete an error message: {error}");
        }
    });
}
