use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::features::*;
use crate::prelude::modules::*;
use crate::prelude::notices::*;
use crate::prelude::types::*;
use crate::prelude::utils::*;
use serenity::all::{
    CommandInteraction, ComponentInteraction, Context, EventHandler, Interaction, InteractionId,
};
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

    async fn answer_error(
        &self,
        ctx: &Context,
        interaction_id: InteractionId,
        interaction_token: &str,
        error: &ModmailError,
    ) {
        let notice = interaction_error_notice(error, &self.config);
        answer_privately(
            &ctx.http,
            &self.config,
            interaction_id,
            interaction_token,
            &notice,
        )
        .await;
    }

    async fn answer_without_running(
        &self,
        ctx: &Context,
        command: CommandInteraction,
        error: ModmailError,
    ) {
        if let Err(failure) = defer_response_ephemeral(ctx, &command).await {
            eprintln!("Failed to defer command {}: {failure}", command.data.name);
            return;
        }
        Invocation::slash(ctx.clone(), command, true)
            .reply_error(&self.config, &error)
            .await;
    }

    async fn handle_click(
        &self,
        ctx: &Context,
        click: &mut ComponentInteraction,
    ) -> ModmailResult<()> {
        if handle_category_component_interaction(ctx, &self.config, click).await {
            return Ok(());
        }
        handle_feature_component_interaction(ctx, &self.config, click)
            .await
            .map_err(failed_to("run a feature"))?;
        handle_thread_component_interaction(ctx, &self.config, click).await?;
        handle_command_component_interaction(ctx, &self.config, click, self.pagination.clone())
            .await
            .map_err(failed_to("change page"))
    }
}

#[async_trait::async_trait]
impl EventHandler for InteractionHandler {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Component(mut click) => {
                if let Err(error) = self.handle_click(&ctx, &mut click).await {
                    self.answer_error(&ctx, click.id, &click.token, &error)
                        .await;
                }
            }
            Interaction::Modal(mut form) => {
                if let Err(error) =
                    handle_thread_modal_interaction(&ctx, &self.config, &mut form).await
                {
                    self.answer_error(&ctx, form.id, &form.token, &error).await;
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
                    let refusal = ModmailError::Permission(PermissionError::NotStaff);
                    self.answer_without_running(&ctx, command, refusal).await;
                    return;
                }

                if self.maintenance_mode.load(Ordering::Relaxed)
                    && let Some(guild_id) = command.guild_id
                    && !is_bot_admin(&ctx, &self.config, Some(guild_id), command.user.id).await
                {
                    let refusal = ModmailError::Command(CommandError::UnderMaintenance);
                    self.answer_without_running(&ctx, command, refusal).await;
                    return;
                }

                let ctx = ctx.clone();
                let command = command.clone();
                let config = self.config.clone();

                match self.registry.slash(command.data.name.as_str()) {
                    Some(handler) => {
                        let slash_options = SlashOptions::from_interaction(&command);
                        let run = match handler.clone().read_slash(&slash_options) {
                            Ok(run) => run,
                            Err(error) => {
                                self.answer_without_running(&ctx, command, error).await;
                                return;
                            }
                        };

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

                        let invocation = Invocation::slash(ctx, command, ephemeral);
                        if let Err(e) = run(&invocation, &config).await {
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
    use crate::prelude::db::*;
    use crate::test_support::*;
    use std::time::Duration;
    use tokio::time::{sleep, timeout};

    const CATEGORY_PROMPT: &str = "**What is your ticket about?**\nIf you do not choose within 5 minutes, your ticket opens in **General**.";

    #[tokio::test]
    async fn a_user_picks_a_category_with_buttons_in_the_language_of_the_server() {
        let mut bot = Bot::start().await;
        bot.config.language.default_language = "fr".to_string();
        bot.offer_category("Paiement").await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm(user_id, "bonjour").await;

        let [prompt] = &bot.messages_sent_to(user_id)[..] else {
            panic!("one prompt expected");
        };
        assert_eq!(
            prompt["embeds"][0]["description"],
            "**De quoi parle votre ticket ?**\nSi vous ne choisissez rien d'ici 5 minutes, votre ticket s'ouvre dans **Général**."
        );
        let buttons = prompt["components"][0]["components"].as_array();
        let labels: Vec<_> = buttons.unwrap().iter().map(|b| &b["label"]).collect();
        assert_eq!(labels, ["Paiement", "Général"]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_the_team_opened_a_ticket_with_them() {
        for (language, text) in [
            (
                "en",
                "The team opened a ticket with you.\n-# Write here to answer.",
            ),
            (
                "fr",
                "L'équipe a ouvert un ticket avec vous.\n-# Écrivez ici pour répondre.",
            ),
        ] {
            let mut bot = Bot::start().await;
            bot.config.language.default_language = language.to_string();
            let user_id = bot.discord.add_member(&[]);
            let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
            let staff = bot.discord.owner_id;
            let form = "thread:create";
            let field = "thread:create:user_id";

            bot.receive_form_in(channel, staff, form, field, &user_id.to_string())
                .await;

            assert_eq!(bot.texts_sent_to(user_id), [text]);
            bot.db.cleanup().await;
        }
    }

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
    async fn a_user_is_told_that_their_waiting_message_was_lost_when_the_database_fails() {
        let bot = Bot::start().await;
        bot.offer_category("Billing").await;
        update_category_settings(true, 1, &bot.db.pool)
            .await
            .expect("short delay");
        let user_id = bot.discord.add_member(&[]);
        bot.receive_dm(user_id, "hello").await;

        bot.db.pool.close().await;

        until(|| bot.texts_sent_to(user_id).len() == 2).await;
        assert_eq!(bot.texts_sent_to(user_id)[1..], [NOT_DELIVERED]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_message_sent_again_after_a_database_failure_reaches_the_team() {
        let mut bot = Bot::start().await;
        bot.offer_category("Billing").await;
        update_category_settings(true, 1, &bot.db.pool)
            .await
            .expect("short delay");
        let user_id = bot.discord.add_member(&[]);
        bot.receive_dm(user_id, "hello").await;
        bot.db.pool.close().await;
        until(|| bot.texts_sent_to(user_id).len() == 2).await;

        bot.reopen_database().await;
        bot.receive_dm(user_id, "hello again").await;

        until(|| !bot.discord.channels_in(bot.inbox).is_empty()).await;
        let ticket = bot.discord.channels_in(bot.inbox)[0];
        until(|| bot.texts_in(ticket).contains(&"hello again".to_string())).await;
        bot.db.cleanup().await;
    }

    async fn until(reached: impl Fn() -> bool) {
        let wait = async {
            while !reached() {
                sleep(Duration::from_millis(20)).await;
            }
        };
        timeout(Duration::from_secs(5), wait)
            .await
            .expect("never happened");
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
