use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::features::*;
use crate::prelude::modules::*;
use crate::prelude::types::*;
use crate::utils::{
    MessageBuilder, defer_response, defer_response_ephemeral, is_bot_admin, is_staff_member,
    is_staff_user, responds_ephemerally,
};
use serenity::all::{Context, EventHandler, Interaction};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone)]
pub struct InteractionHandler {
    pub config: Arc<Config>,
    pub registry: Arc<CommandRegistry>,
    pub pagination: PaginationStore,
    pub maintenance_mode: Arc<AtomicBool>,
}

impl InteractionHandler {
    pub fn new(
        config: &Config,
        registry: Arc<CommandRegistry>,
        pagination: PaginationStore,
        maintenance_mode: Arc<AtomicBool>,
    ) -> Self {
        Self {
            config: Arc::new(config.clone()),
            registry,
            pagination,
            maintenance_mode,
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for InteractionHandler {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Component(mut comp) => {
                match handle_category_component_interaction(&ctx, &self.config, &comp).await {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("category interaction error: {e:?}");
                        return;
                    }
                }
                if handle_feature_component_interaction(&ctx, &self.config, &comp)
                    .await
                    .is_err()
                {
                    return;
                }
                if handle_thread_component_interaction(&ctx, &self.config, &mut comp)
                    .await
                    .is_err()
                {
                    return;
                }
                if handle_command_component_interaction(
                    &ctx,
                    &self.config,
                    &mut comp,
                    self.pagination.clone(),
                )
                .await
                .is_err()
                {
                    return;
                }
            }
            Interaction::Modal(mut modal) => {
                if handle_thread_modal_interaction(&ctx, &self.config, &mut modal)
                    .await
                    .is_err()
                {
                    return;
                }
            }
            Interaction::Command(command) => {
                let community_command = self.registry.is_community(command.data.name.as_str());
                let is_staff = match command.guild_id {
                    Some(_) if community_command => {
                        is_staff_user(&ctx, &self.config, command.user.id).await
                    }
                    Some(guild_id) => {
                        is_staff_member(&ctx, &self.config, guild_id, command.user.id).await
                    }
                    None => true,
                };
                if !is_staff {
                    if defer_response_ephemeral(&ctx, &command).await.is_ok()
                        && let Some(error_handler) = &self.config.error_handler
                    {
                        let _ = error_handler
                            .reply_to_command_with_error(&ctx, &command, &permission_denied())
                            .await;
                    }
                    return;
                }

                if self.maintenance_mode.load(Ordering::Relaxed)
                    && let Some(guild_id) = command.guild_id
                    && !is_bot_admin(&ctx, &self.config, Some(guild_id), command.user.id).await
                {
                    defer_response(&ctx, &command, &self.config).await.ok();

                    let _ = MessageBuilder::system_message(&ctx, &self.config)
                        .translated_content(
                            "status.maintenance_mode_active",
                            None,
                            Some(command.user.id),
                            command.guild_id.map(|g| g.get()),
                        )
                        .await
                        .send_interaction_followup(&command, true)
                        .await;
                    return;
                }

                let ctx = ctx.clone();
                let command = command.clone();
                let config = self.config.clone();

                match self.registry.slash(command.data.name.as_str()) {
                    Some(handler) => {
                        let ephemeral =
                            handler.ephemeral() || responds_ephemerally(&command, &config);
                        let deferred = if ephemeral {
                            defer_response_ephemeral(&ctx, &command).await
                        } else {
                            defer_response(&ctx, &command, &config).await
                        };
                        if let Err(e) = deferred {
                            eprintln!("Failed to defer command {}: {}", command.data.name, e);
                            return;
                        }

                        let slash_options = SlashOptions::from_interaction(&command);
                        let invocation = Invocation::slash(ctx, command, ephemeral);
                        if let Err(e) = handler
                            .run_slash(&slash_options, &invocation, &config)
                            .await
                        {
                            invocation.reply_error(&config, &e).await;
                        }
                    }
                    None => eprintln!("Command {} not found", command.data.name),
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::*;

    const CATEGORY_PROMPT: &str = "Please choose a category for your ticket. If you don't choose within 5 minutes, your ticket will be created in the default inbox.";

    #[tokio::test]
    async fn a_picked_category_opens_a_ticket_with_every_waiting_message() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm(user_id, "hello").await;
        bot.receive_dm(user_id, "is anyone there?").await;
        bot.receive_click(user_id, "Billing").await;

        let tickets = bot.discord.channels_in(billing);
        assert_eq!(tickets.len(), 1);
        assert!(
            bot.texts_in(tickets[0])
                .ends_with(&["hello".to_string(), "is anyone there?".to_string()])
        );
        assert_eq!(bot.texts_sent_to(user_id), [CATEGORY_PROMPT, WELCOME]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_once_that_the_ticket_of_their_picked_category_could_not_be_opened() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.delete_channel(billing);

        bot.receive_dm(user_id, "hello").await;
        bot.receive_click(user_id, "Billing").await;

        assert_eq!(bot.texts_sent_to(user_id), [CATEGORY_PROMPT, NOT_DELIVERED]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_can_send_their_message_again_after_their_ticket_could_not_be_opened() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.delete_channel(billing);
        bot.receive_dm(user_id, "hello").await;
        bot.receive_click(user_id, "Billing").await;

        bot.receive_dm(user_id, "hello again").await;
        bot.receive_click(user_id, "General").await;

        assert_eq!(
            bot.texts_sent_to(user_id),
            [CATEGORY_PROMPT, NOT_DELIVERED, CATEGORY_PROMPT, WELCOME]
        );
        let tickets = bot.discord.channels_in(bot.inbox);
        assert_eq!(tickets.len(), 1);
        assert_eq!(bot.texts_in(tickets[0]).last().unwrap(), "hello again");
        assert!(!bot.texts_in(tickets[0]).contains(&"hello".to_string()));
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_once_however_many_waiting_messages_did_not_reach_their_ticket() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.make_new_channels_read_only();

        bot.receive_dm(user_id, "hello").await;
        bot.receive_dm(user_id, "is anyone there?").await;
        bot.receive_click(user_id, "Billing").await;

        assert_eq!(bot.discord.channels_in(billing).len(), 1);
        assert_eq!(
            bot.texts_sent_to(user_id),
            [CATEGORY_PROMPT, WELCOME, NOT_DELIVERED]
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_once_that_their_waiting_message_could_not_be_read_back() {
        let bot = Bot::start().await;
        bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm(user_id, "hello").await;
        bot.discord.make_received_messages_unreadable();
        bot.receive_click(user_id, "Billing").await;

        assert_eq!(
            bot.texts_sent_to(user_id),
            [CATEGORY_PROMPT, WELCOME, NOT_DELIVERED]
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_nothing_about_a_waiting_message_they_deleted() {
        let bot = Bot::start().await;
        bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm(user_id, "hello").await;
        bot.discord.delete_received_messages();
        bot.receive_click(user_id, "Billing").await;

        assert_eq!(bot.texts_sent_to(user_id), [CATEGORY_PROMPT, WELCOME]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_who_clicks_twice_is_told_only_once_that_their_ticket_could_not_be_opened() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.delete_channel(billing);

        bot.receive_dm(user_id, "hello").await;
        tokio::join!(
            bot.receive_click(user_id, "Billing"),
            bot.receive_click(user_id, "Billing")
        );

        assert_eq!(bot.texts_sent_to(user_id), [CATEGORY_PROMPT, NOT_DELIVERED]);
        bot.db.cleanup().await;
    }
}
