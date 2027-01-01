use crate::prelude::commands::Invocation;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use serenity::all::{
    ChannelId, Colour, CommandInteraction, Context, CreateAttachment, CreateEmbed,
    CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponseFollowup, CreateMessage,
    EditMessage, Message, MessageId, RoleId, Timestamp, UserId,
};
use serenity::builder::{CreateActionRow, CreateInteractionResponseMessage};
use sqlx::SqlitePool;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum MessageSender {
    User {
        user_id: UserId,
        username: String,
    },
    Staff {
        user_id: UserId,
        username: String,
        role: Option<String>,
        message_number: Option<u64>,
        anonymous: bool,
    },
    System {
        user_id: UserId,
        username: String,
    },
}

#[derive(Debug, Clone)]
pub enum MessageTarget {
    Channel(ChannelId),
    User(UserId),
}

#[derive(Debug, Clone)]
pub struct MessageBuilder<'a> {
    ctx: &'a Context,
    config: &'a Config,
    content: String,
    sender: Option<MessageSender>,
    target: Option<MessageTarget>,
    attachments: Vec<CreateAttachment>,
    force_embed: Option<bool>,
    custom_color: Option<u32>,
    footer_text: Option<String>,
    bot_user_id: UserId,
    components: Option<Vec<CreateActionRow>>,
    ephemeral: bool,
    mention: Vec<UserId>,
    mention_roles: Vec<RoleId>,
    custom_embed: Option<CreateEmbed>,
}

impl<'a> MessageBuilder<'a> {
    pub fn new(ctx: &'a Context, config: &'a Config) -> Self {
        let bot_user_id = ctx.cache.current_user().id;
        Self {
            ctx,
            config,
            content: String::new(),
            sender: None,
            target: None,
            attachments: Vec::new(),
            force_embed: None,
            custom_color: None,
            footer_text: None,
            bot_user_id,
            components: None,
            ephemeral: false,
            mention: Vec::<UserId>::new(),
            mention_roles: Vec::new(),
            custom_embed: None,
        }
    }

    pub fn content<S: Into<String>>(mut self, content: S) -> Self {
        self.content = content.into();
        self
    }

    pub fn components(mut self, components: Vec<CreateActionRow>) -> Self {
        self.components = Some(components);
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn as_user(mut self, user_id: UserId, username: String) -> Self {
        self.sender = Some(MessageSender::User { user_id, username });
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn as_staff(mut self, user_id: UserId, username: String) -> Self {
        self.sender = Some(MessageSender::Staff {
            user_id,
            username,
            role: None,
            message_number: None,
            anonymous: false,
        });
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn as_anonymous_staff(mut self, user_id: UserId) -> Self {
        let bot_name = self.ctx.cache.current_user().name.clone();

        self.sender = Some(MessageSender::Staff {
            user_id,
            username: bot_name,
            role: None,
            message_number: None,
            anonymous: true,
        });
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn as_system(mut self, user_id: UserId, username: String) -> Self {
        self.sender = Some(MessageSender::System { user_id, username });
        self
    }

    pub fn mention(mut self, mention: Vec<UserId>) -> Self {
        self.mention.extend(mention);
        self
    }

    pub fn mention_roles(mut self, roles: Vec<RoleId>) -> Self {
        self.mention_roles.extend(roles);
        self
    }

    pub fn ephemeral(mut self, ephemeral: bool) -> Self {
        if ephemeral {
            self.ephemeral = ephemeral;
        }
        self
    }

    pub fn with_role<S: Into<String>>(mut self, role: S) -> Self {
        if let Some(MessageSender::Staff { role: r, .. }) = &mut self.sender {
            *r = Some(role.into());
        }
        self
    }

    pub fn with_message_number(mut self, number: u64) -> Self {
        if let Some(MessageSender::Staff {
            message_number: n, ..
        }) = &mut self.sender
        {
            *n = Some(number);
        }
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn to_channel(mut self, channel_id: ChannelId) -> Self {
        self.target = Some(MessageTarget::Channel(channel_id));
        self
    }

    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn to_user(mut self, user_id: UserId) -> Self {
        self.target = Some(MessageTarget::User(user_id));
        self
    }

    pub fn add_attachments(mut self, attachments: Vec<CreateAttachment>) -> Self {
        self.attachments.extend(attachments);
        self
    }

    pub fn color(mut self, color: u32) -> Self {
        self.custom_color = Some(color);
        self
    }

    pub fn footer<S: Into<String>>(mut self, text: S) -> Self {
        self.footer_text = Some(text.into());
        self
    }

    pub fn build_embed_only(mut self, embed: CreateEmbed) -> Self {
        self.custom_embed = Some(embed);
        self
    }

    pub async fn translated_content(
        mut self,
        key: &str,
        params: Option<&HashMap<String, String>>,
        user_id: Option<UserId>,
        guild_id: Option<u64>,
    ) -> Self {
        let content =
            get_translated_message(self.config, key, params, user_id, guild_id, None).await;
        self.content = content;
        self
    }

    async fn should_use_embed(&self) -> bool {
        self.force_embed
            .unwrap_or(self.config.thread.embedded_message)
    }

    async fn get_message_color(&self) -> u32 {
        if let Some(color) = self.custom_color {
            return color;
        }

        match &self.sender {
            Some(MessageSender::User { .. }) => {
                hex_string_to_int(&self.config.thread.user_message_color) as u32
            }
            Some(MessageSender::Staff { .. }) => {
                hex_string_to_int(&self.config.thread.staff_message_color) as u32
            }
            Some(MessageSender::System { .. }) => {
                hex_string_to_int(&self.config.thread.system_message_color) as u32
            }
            None => 0x36393F,
        }
    }

    async fn get_user_avatar_url(&self, user_id: UserId) -> String {
        match user_id.to_user(&self.ctx).await {
            Ok(user) => user
                .avatar_url()
                .unwrap_or_else(|| user.default_avatar_url()),
            Err(_) => String::new(),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "conversation messages and the owner's texts are not Notices"
    )]
    async fn build_embed(&self) -> CreateEmbed {
        let mut embed = CreateEmbed::new()
            .color(Colour::new(self.get_message_color().await))
            .timestamp(Timestamp::now());

        if !self.content.trim().is_empty() {
            let formatted_content = if self.config.thread.block_quote {
                format!(">>> {}", self.content)
            } else {
                self.content.clone()
            };
            embed = embed.description(formatted_content);
        }

        if let Some(sender) = &self.sender {
            match sender {
                MessageSender::User { user_id, username } => {
                    let avatar_url = self.get_user_avatar_url(*user_id).await;
                    embed = embed.author(CreateEmbedAuthor::new(username).icon_url(avatar_url));
                }
                MessageSender::Staff {
                    user_id,
                    username,
                    role,
                    anonymous,
                    ..
                } => {
                    let display_name = if *anonymous {
                        self.ctx.cache.current_user().name.clone()
                    } else if let Some(role) = role {
                        format!("{}  ({})", username, role)
                    } else {
                        username.clone()
                    };

                    let avatar_url = if *anonymous {
                        self.get_user_avatar_url(self.bot_user_id).await
                    } else {
                        self.get_user_avatar_url(*user_id).await
                    };

                    embed = embed.author(CreateEmbedAuthor::new(display_name).icon_url(avatar_url));
                }
                MessageSender::System { user_id, username } => {
                    let avatar_url = self.get_user_avatar_url(*user_id).await;
                    embed = embed.author(CreateEmbedAuthor::new(username).icon_url(avatar_url));
                }
            }
        }

        let mut footer_parts = Vec::new();

        if let Some(MessageSender::Staff {
            message_number: Some(num),
            ..
        }) = &self.sender
        {
            let mut params = HashMap::new();
            params.insert("number".to_string(), num.to_string());
            params.insert("prefix".to_string(), self.config.command.prefix.clone());

            if let Ok(footer_text) = tokio::task::spawn_blocking({
                let config = self.config.clone();
                let params = params.clone();
                move || {
                    tokio::runtime::Handle::current().block_on(get_translated_message(
                        &config,
                        "reply_numbering.footer",
                        Some(&params),
                        None,
                        None,
                        None,
                    ))
                }
            })
            .await
            {
                footer_parts.push(footer_text);
            }
        }

        if let Some(custom_footer) = &self.footer_text {
            footer_parts.push(custom_footer.clone());
        }

        if !footer_parts.is_empty() {
            embed = embed.footer(CreateEmbedFooter::new(footer_parts.join(" • ")));
        }

        embed
    }

    fn build_plain_message(&self) -> String {
        if self.content.trim().is_empty() {
            return String::new();
        }

        let base_message = match &self.sender {
            Some(MessageSender::User { username, .. }) => {
                format!("**{}**: {}", username, self.content)
            }
            Some(MessageSender::Staff {
                username,
                role,
                message_number,
                anonymous,
                ..
            }) => {
                let display_name = if *anonymous {
                    self.ctx.cache.current_user().name.clone()
                } else if let Some(role) = role {
                    format!("{}  ({})", username, role)
                } else {
                    username.clone()
                };

                let mut msg = format!("**{}**: {}", display_name, self.content);

                if let Some(num) = message_number {
                    let mut params = HashMap::new();
                    params.insert("number".to_string(), num.to_string());
                    params.insert("prefix".to_string(), self.config.command.prefix.clone());

                    let config_clone = self.config.clone();
                    let params_clone = params.clone();
                    let footer = tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(get_translated_message(
                            &config_clone,
                            "reply_numbering.text_footer",
                            Some(&params_clone),
                            None,
                            None,
                            None,
                        ))
                    });
                    msg.push_str(&format!("\n\n{}", footer));
                }

                msg
            }
            Some(MessageSender::System { username, .. }) => {
                format!("**{}**: {}", username, self.content)
            }
            None => self.content.clone(),
        };

        if let Some(custom_footer) = &self.footer_text {
            format!("{}\n\n*{}*", base_message, custom_footer)
        } else {
            base_message
        }
    }

    pub async fn send(self, to_be_recorded: bool) -> Result<Message, ModmailError> {
        let pool = match &self.config.db_pool {
            Some(pool) => pool,
            None => {
                return Err(ModmailError::Database(DatabaseError::ConnectionFailed));
            }
        };

        let target = self
            .target
            .clone()
            .ok_or_else(|| serenity::Error::Other("No target specified for message"))?;

        let message = self.build_create_message().await;

        let thread_id: Option<String>;
        let mut dm_message_id: Option<String> = None;

        let message = match target {
            MessageTarget::Channel(channel_id) => {
                let db_thread_id =
                    match get_thread_by_channel_id(&channel_id.to_string(), pool).await {
                        Some(thread) => Some(thread.id.clone()),
                        None => None,
                    };

                thread_id = db_thread_id;

                let message = match channel_id.send_message(&self.ctx.http, message).await {
                    Ok(message) => message,
                    Err(err) => return Err(ModmailError::from(err)),
                };

                Ok(message)
            }
            MessageTarget::User(user_id) => {
                let db_thread_id = match get_thread_by_user_id(user_id, pool).await {
                    Some(thread) => Some(thread.id.clone()),
                    None => None,
                };

                thread_id = db_thread_id;

                let dm_channel = user_id.create_dm_channel(&self.ctx.http).await?;

                let message = match dm_channel.send_message(&self.ctx.http, message).await {
                    Ok(message) => message,
                    Err(err) => return Err(ModmailError::from(err)),
                };

                dm_message_id = Some(message.id.to_string());

                Ok(message)
            }
        };

        let message = match message {
            Ok(msg) => msg,
            Err(e) => return Err(e),
        };

        if to_be_recorded {
            let _ = insert_staff_message(
                self.ctx,
                &message,
                dm_message_id,
                &thread_id.unwrap_or_default(),
                self.bot_user_id,
                false,
                pool,
                self.config,
                None,
            )
            .await;
        }

        Ok(message)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "conversation messages and the owner's texts are not Notices"
    )]
    pub async fn build_create_message(&self) -> CreateMessage {
        let mut message = CreateMessage::new();
        let mut text = String::new();

        if let Some(embed) = &self.custom_embed {
            message = message.embed(embed.clone());
        } else if self.should_use_embed().await {
            message = message.embed(self.build_embed().await);

            if !self.mention.is_empty() {
                let mentions: Vec<String> =
                    self.mention.iter().map(|id| format!("<@{}>", id)).collect();
                text = mentions.join(" ");
            }
        } else {
            text = self.build_plain_message();
        }

        message =
            message.allowed_mentions(allowed_pings(&text, &self.mention, &self.mention_roles));
        if !text.is_empty() {
            message = message.content(text);
        }

        for attachment in &self.attachments {
            message = message.add_file(attachment.clone());
        }

        if let Some(components) = &self.components {
            message = message.components(components.clone());
        }

        message
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "conversation messages and the owner's texts are not Notices"
    )]
    pub async fn build_edit_message(&self) -> EditMessage {
        let mut message = EditMessage::new();

        if self.should_use_embed().await {
            message = message.embed(self.build_embed().await);
            message = message.content("");
        } else {
            let content = self.build_plain_message();
            if !content.is_empty() {
                message = message.content(content);
            }
        }

        if let Some(components) = &self.components {
            message = message.components(components.clone());
        }

        message
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "conversation messages and the owner's texts are not Notices"
    )]
    pub async fn build_interaction_message(&self) -> CreateInteractionResponseMessage {
        let mut message = CreateInteractionResponseMessage::new();

        if self.should_use_embed().await {
            message = message.embed(self.build_embed().await);
            message = message.content("");
        } else {
            let content = self.build_plain_message();
            if !content.is_empty() {
                message = message.content(content);
            }
        }

        if let Some(components) = &self.components {
            message = message.components(components.clone());
        }

        message = message.ephemeral(self.ephemeral);

        message
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "conversation messages and the owner's texts are not Notices"
    )]
    pub async fn build_interaction_message_followup(&self) -> CreateInteractionResponseFollowup {
        let mut message = CreateInteractionResponseFollowup::new();

        if let Some(embed) = &self.custom_embed {
            message = message.embed(embed.clone());
        } else if self.should_use_embed().await {
            message = message.embed(self.build_embed().await);
            message = message.content("");
        } else {
            let content = self.build_plain_message();
            if !content.is_empty() {
                message = message.content(content);
            }
        }

        if !self.attachments.is_empty() {
            for attachment in &self.attachments {
                message = message.add_file(attachment.clone());
            }
        }

        if let Some(components) = &self.components {
            message = message.components(components.clone());
        }

        message = message.ephemeral(self.ephemeral);

        message
    }

    pub async fn build(self) -> CreateMessage {
        self.build_create_message().await
    }

    pub async fn send_interaction_followup(
        self,
        command: &CommandInteraction,
        to_be_recorded: bool,
    ) -> Result<Message, ModmailError> {
        let pool = match &self.config.db_pool {
            Some(pool) => pool,
            None => {
                return Err(ModmailError::Database(DatabaseError::ConnectionFailed));
            }
        };

        let response = self.build_interaction_message_followup().await;

        let message = command
            .create_followup(&self.ctx.http, response)
            .await
            .map_err(ModmailError::from)?;

        if to_be_recorded {
            let thread_id = get_thread_by_channel_id(&command.channel_id.to_string(), pool)
                .await
                .map(|t| t.id)
                .unwrap_or_default();

            let _ = insert_staff_message(
                self.ctx,
                &message,
                None,
                &thread_id,
                self.bot_user_id,
                false,
                pool,
                self.config,
                None,
            )
            .await;
        }

        Ok(message)
    }
}

impl<'a> MessageBuilder<'a> {
    pub fn user_message(
        ctx: &'a Context,
        config: &'a Config,
        user_id: UserId,
        username: String,
    ) -> Self {
        Self::new(ctx, config).as_user(user_id, username)
    }

    pub fn staff_message(
        ctx: &'a Context,
        config: &'a Config,
        user_id: UserId,
        username: String,
    ) -> Self {
        Self::new(ctx, config).as_staff(user_id, username)
    }

    pub fn anonymous_staff_message(ctx: &'a Context, config: &'a Config, user_id: UserId) -> Self {
        Self::new(ctx, config).as_anonymous_staff(user_id)
    }

    pub fn system_message(ctx: &'a Context, config: &'a Config) -> Self {
        let bot_id = ctx.cache.current_user().id;
        let bot_name = ctx.cache.current_user().name.clone();
        Self::new(ctx, config).as_system(bot_id, bot_name)
    }
}

pub struct StaffReply<'a> {
    ctx: &'a Context,
    config: &'a Config,
    thread_id: String,
    thread_channel: Option<ChannelId>,
    dm_user_id: Option<UserId>,
    staff_user_id: UserId,
    staff_username: String,
    is_anonymous: bool,
    message_number: u64,
    content: String,
    attachments: Vec<CreateAttachment>,
}

impl<'a> StaffReply<'a> {
    pub fn new(
        ctx: &'a Context,
        config: &'a Config,
        thread_id: String,
        staff_user_id: UserId,
        staff_username: String,
        message_number: u64,
    ) -> Self {
        Self {
            ctx,
            config,
            thread_id,
            thread_channel: None,
            dm_user_id: None,
            staff_user_id,
            staff_username,
            is_anonymous: false,
            message_number,
            content: String::new(),
            attachments: Vec::new(),
        }
    }

    pub fn anonymous(mut self, anonymous: bool) -> Self {
        self.is_anonymous = anonymous;
        self
    }
    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn to_thread(mut self, channel_id: ChannelId) -> Self {
        self.thread_channel = Some(channel_id);
        self
    }
    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn to_user(mut self, user_id: UserId) -> Self {
        self.dm_user_id = Some(user_id);
        self
    }
    pub fn content<S: Into<String>>(mut self, content: S) -> Self {
        self.content = content.into();
        self
    }
    pub fn add_attachments(mut self, files: Vec<CreateAttachment>) -> Self {
        self.attachments.extend(files);
        self
    }

    async fn get_top_role_name(&self, thread_channel: ChannelId) -> Option<String> {
        if let Ok(channel) = thread_channel.to_channel(&self.ctx.http).await {
            use serenity::all::Channel;
            let guild_id_opt = match &channel {
                Channel::Guild(guild_channel) => Some(guild_channel.guild_id),
                _ => None,
            };

            if let Some(guild_id) = guild_id_opt
                && let (Ok(member), Ok(roles_map)) = (
                    guild_id.member(&self.ctx.http, self.staff_user_id).await,
                    guild_id.roles(&self.ctx.http).await,
                )
            {
                member
                    .roles
                    .iter()
                    .filter_map(|rid| roles_map.get(rid))
                    .filter(|r| r.name != "@everyone")
                    .max_by_key(|r| r.position)
                    .map(|r| r.name.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    async fn build_and_send_message(&self, top_role_name: Option<String>) -> Option<Message> {
        let dm_user = self.dm_user_id?;
        match self.dm_message(dm_user, &top_role_name).send(true).await {
            Ok(m) => Some(m),
            Err(e) => {
                eprintln!("Failed to send DM to user: {}", e);
                None
            }
        }
    }

    fn dm_message(&self, dm_user: UserId, top_role_name: &Option<String>) -> MessageBuilder<'a> {
        let mut dm_builder = if self.is_anonymous {
            MessageBuilder::anonymous_staff_message(self.ctx, self.config, self.staff_user_id)
        } else {
            MessageBuilder::staff_message(
                self.ctx,
                self.config,
                self.staff_user_id,
                self.staff_username.clone(),
            )
        };
        if !self.is_anonymous
            && let Some(role_name) = top_role_name
        {
            dm_builder = dm_builder.with_role(role_name.clone());
        }

        dm_builder
            .content(self.content.clone())
            .add_attachments(self.attachments.clone())
            .color(hex_string_to_int(&self.config.thread.staff_message_color) as u32)
            .to_user(dm_user)
    }

    fn thread_message(&self, top_role_name: &Option<String>) -> MessageBuilder<'a> {
        let mut builder = if self.is_anonymous {
            MessageBuilder::anonymous_staff_message(self.ctx, self.config, self.staff_user_id)
                .as_staff(
                    self.staff_user_id,
                    format!("{} ({})", self.staff_username, "Anonymous"),
                )
        } else {
            MessageBuilder::staff_message(
                self.ctx,
                self.config,
                self.staff_user_id,
                self.staff_username.clone(),
            )
        };

        if !self.is_anonymous
            && let Some(role_name) = top_role_name
        {
            builder = builder.with_role(role_name.clone());
        }

        builder
            .content(self.content.clone())
            .with_message_number(self.message_number)
            .add_attachments(self.attachments.clone())
    }

    async fn deliver_and_record(
        self,
        thread_msg: Message,
        top_role_name: Option<String>,
        pool: &SqlitePool,
    ) -> (Message, Option<Message>) {
        let dm_msg_opt: Option<Message> = self.build_and_send_message(top_role_name).await;

        let dm_id_opt = dm_msg_opt.as_ref().map(|m| m.id.to_string());
        if let Err(e) = insert_staff_message(
            self.ctx,
            &thread_msg,
            dm_id_opt,
            &self.thread_id,
            self.staff_user_id,
            self.is_anonymous,
            pool,
            self.config,
            Some(self.message_number as i64),
        )
        .await
        {
            eprintln!("Error inserting staff message: {}", e);
        }

        (thread_msg, dm_msg_opt)
    }

    fn thread_channel(&self) -> Result<ChannelId, ModmailError> {
        self.thread_channel
            .ok_or_else(|| serenity::Error::Other("No thread channel for StaffReply").into())
    }

    pub async fn send_and_record(
        self,
        invocation: &Invocation,
        pool: &SqlitePool,
    ) -> Result<(Message, Option<Message>), ModmailError> {
        let thread_channel = self.thread_channel()?;
        let top_role_name = self.get_top_role_name(thread_channel).await;

        let thread_msg = invocation
            .reply_unrecorded(self.thread_message(&top_role_name))
            .await?;

        Ok(self
            .deliver_and_record(thread_msg, top_role_name, pool)
            .await)
    }

    pub async fn edit_sent(
        self,
        thread_message_id: MessageId,
        dm_message_id: Option<MessageId>,
    ) -> Result<(), ModmailError> {
        let thread_channel = self.thread_channel()?;
        let top_role_name = self.get_top_role_name(thread_channel).await;
        let edit_failed =
            |e: serenity::Error| ModmailError::Message(MessageError::EditFailed(e.to_string()));

        let thread_edit = self
            .thread_message(&top_role_name)
            .build_edit_message()
            .await;
        thread_channel
            .edit_message(&self.ctx.http, thread_message_id, thread_edit)
            .await
            .map_err(edit_failed)?;

        if let (Some(dm_message_id), Some(dm_user)) = (dm_message_id, self.dm_user_id) {
            let dm_edit = self
                .dm_message(dm_user, &top_role_name)
                .build_edit_message()
                .await;
            let dm_channel = dm_user
                .create_dm_channel(self.ctx)
                .await
                .map_err(|e| ModmailError::Message(MessageError::DmAccessFailed(e.to_string())))?;
            dm_channel
                .edit_message(&self.ctx.http, dm_message_id, dm_edit)
                .await
                .map_err(edit_failed)?;
        }
        Ok(())
    }
}

pub struct UserIncoming<'a> {
    ctx: &'a Context,
    config: &'a Config,
    thread_id: String,
    dm_msg: &'a Message,
    thread_channel: Option<ChannelId>,
    content: String,
    attachments: Vec<CreateAttachment>,
    is_anonymous: bool,
}

impl<'a> UserIncoming<'a> {
    pub fn new(
        ctx: &'a Context,
        config: &'a Config,
        thread_id: String,
        dm_msg: &'a Message,
    ) -> Self {
        Self {
            ctx,
            config,
            thread_id,
            dm_msg,
            thread_channel: None,
            content: String::new(),
            attachments: Vec::new(),
            is_anonymous: false,
        }
    }
    #[allow(
        clippy::wrong_self_convention,
        reason = "fluent builder method, takes and returns the builder"
    )]
    pub fn to_thread(mut self, channel_id: ChannelId) -> Self {
        self.thread_channel = Some(channel_id);
        self
    }
    pub fn content<S: Into<String>>(mut self, content: S) -> Self {
        self.content = content.into();
        self
    }
    pub fn add_attachments(mut self, files: Vec<CreateAttachment>) -> Self {
        self.attachments.extend(files);
        self
    }
    pub fn anonymous(mut self, anonymous: bool) -> Self {
        self.is_anonymous = anonymous;
        self
    }

    pub async fn send_and_record(self, pool: &SqlitePool) -> Result<Message, ModmailError> {
        let thread_channel = self
            .thread_channel
            .ok_or_else(|| serenity::Error::Other("No thread channel for UserIncoming"))?;
        let builder = MessageBuilder::user_message(
            self.ctx,
            self.config,
            self.dm_msg.author.id,
            self.dm_msg.author.name.clone(),
        )
        .content(self.content)
        .add_attachments(self.attachments)
        .to_channel(thread_channel);

        let sent = builder.send(false).await?;
        if let Err(e) = insert_user_message_with_ids(
            self.dm_msg,
            &sent,
            &self.thread_id,
            self.is_anonymous,
            pool,
            self.config,
        )
        .await
        {
            eprintln!("Error inserting user message: {}", e);
        }
        Ok(sent)
    }
}

impl<'a> MessageBuilder<'a> {
    pub fn begin_staff_reply(
        ctx: &'a Context,
        config: &'a Config,
        thread_id: String,
        staff_user_id: UserId,
        staff_username: String,
        message_number: u64,
    ) -> StaffReply<'a> {
        StaffReply::new(
            ctx,
            config,
            thread_id,
            staff_user_id,
            staff_username,
            message_number,
        )
    }

    pub fn begin_user_incoming(
        ctx: &'a Context,
        config: &'a Config,
        thread_id: String,
        dm_msg: &'a Message,
    ) -> UserIncoming<'a> {
        UserIncoming::new(ctx, config, thread_id, dm_msg)
    }
}
