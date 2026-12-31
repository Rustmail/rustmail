use crate::test_support::*;
use axum::http::StatusCode;
use rustmail_types::api::panel_permissions::PanelPermission;
use serde_json::Value;
use serenity::all::{ChannelId, Permissions};
use uuid::Uuid;

impl Panel {
    async fn open_ticket(&self, channel_id: ChannelId) -> String {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO threads (id, user_id, user_name, channel_id) VALUES (?, ?, 'user', ?)",
        )
        .bind(&id)
        .bind(unique_id() as i64)
        .bind(channel_id.to_string())
        .execute(&self.db.pool)
        .await
        .expect("insert ticket");
        id
    }

    async fn closed_ticket(&self, recorded_category: Option<&str>) -> String {
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO threads (id, user_id, user_name, channel_id, status, category_id) VALUES (?, ?, 'user', ?, 0, ?)")
            .bind(&id)
            .bind(unique_id() as i64)
            .bind(unique_id().to_string())
            .bind(recorded_category)
            .execute(&self.db.pool)
            .await
            .expect("insert closed ticket");
        id
    }

    async fn get(&self, user_id: u64, query: &str) -> reqwest::Response {
        reqwest::Client::new()
            .get(format!("{}/api/bot/tickets?{query}", self.url))
            .header("Cookie", self.sign_in(user_id).await)
            .send()
            .await
            .expect("call the tickets route")
    }

    async fn read_ticket(&self, user_id: u64, ticket_id: &str) -> StatusCode {
        self.get(user_id, &format!("id={ticket_id}")).await.status()
    }

    async fn list_tickets(&self, user_id: u64, status: i64) -> Vec<String> {
        let page: Value = self
            .get(user_id, &format!("status={status}"))
            .await
            .json()
            .await
            .expect("list of tickets");
        let mut ids: Vec<String> = page["threads"]
            .as_array()
            .expect("threads")
            .iter()
            .map(|ticket| ticket["id"].as_str().expect("ticket id").to_string())
            .collect();
        ids.sort();
        ids
    }

    async fn list_status(&self, user_id: u64) -> StatusCode {
        self.get(user_id, "status=1").await.status()
    }
}

#[tokio::test]
async fn view_panel_alone_cannot_read_tickets() {
    let panel = Panel::start().await;
    let support = panel.discord.add_role(Permissions::empty());
    let category = panel.discord.add_category_visible_to(support);
    let channel = panel.discord.add_ticket_channel(Some(category));
    let ticket = panel.open_ticket(channel).await;
    let viewer = panel.discord.add_member(&[support]);
    panel.grant(viewer, PanelPermission::ViewPanel).await;

    assert_eq!(
        panel.read_ticket(viewer, &ticket).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(panel.list_status(viewer).await, StatusCode::FORBIDDEN);
    panel.db.cleanup().await;
}

#[tokio::test]
async fn manage_tickets_reads_an_open_ticket_only_with_access_to_its_discord_category() {
    let panel = Panel::start().await;
    let support = panel.discord.add_role(Permissions::empty());
    let category = panel.discord.add_category_visible_to(support);
    let channel = panel.discord.add_ticket_channel(Some(category));
    let ticket = panel.open_ticket(channel).await;
    let insider = panel.discord.add_member(&[support]);
    let outsider = panel.discord.add_member(&[]);
    panel.grant(insider, PanelPermission::ManageTickets).await;
    panel.grant(outsider, PanelPermission::ManageTickets).await;

    assert_eq!(panel.read_ticket(insider, &ticket).await, StatusCode::OK);
    assert_eq!(
        panel.read_ticket(outsider, &ticket).await,
        StatusCode::FORBIDDEN
    );
    panel.db.cleanup().await;
}

#[tokio::test]
async fn manage_tickets_lists_only_open_tickets_from_accessible_discord_categories() {
    let panel = Panel::start().await;
    let support = panel.discord.add_role(Permissions::empty());
    let management = panel.discord.add_role(Permissions::empty());
    let support_category = panel.discord.add_category_visible_to(support);
    let management_category = panel.discord.add_category_visible_to(management);
    let support_ticket = panel
        .open_ticket(panel.discord.add_ticket_channel(Some(support_category)))
        .await;
    panel
        .open_ticket(panel.discord.add_ticket_channel(Some(management_category)))
        .await;
    let supporter = panel.discord.add_member(&[support]);
    panel.grant(supporter, PanelPermission::ManageTickets).await;

    assert_eq!(panel.list_tickets(supporter, 1).await, vec![support_ticket]);
    panel.db.cleanup().await;
}

#[tokio::test]
async fn manage_tickets_cannot_read_tickets_whose_discord_category_is_unknown() {
    let panel = Panel::start().await;
    let supporter = panel.discord.add_member(&[]);
    panel.grant(supporter, PanelPermission::ManageTickets).await;
    let deleted_channel = ChannelId::new(unique_id());
    let tickets = [
        panel.closed_ticket(None).await,
        panel.closed_ticket(Some("")).await,
        panel.open_ticket(deleted_channel).await,
        panel
            .open_ticket(panel.discord.add_ticket_channel(None))
            .await,
    ];

    for ticket in &tickets {
        assert_eq!(
            panel.read_ticket(supporter, ticket).await,
            StatusCode::FORBIDDEN
        );
    }
    assert!(panel.list_tickets(supporter, 0).await.is_empty());
    assert!(panel.list_tickets(supporter, 1).await.is_empty());
    panel.db.cleanup().await;
}

#[tokio::test]
async fn bot_admins_read_every_ticket() {
    let discord = FakeDiscord::start().await;
    let administrator_role = discord.add_role(Permissions::ADMINISTRATOR);
    let super_admin_role = discord.add_role(Permissions::empty());
    let management = discord.add_role(Permissions::empty());
    let super_admin = discord.add_member(&[]);
    let bot_admins = [
        discord.owner_id,
        discord.add_member(&[administrator_role]),
        super_admin,
        discord.add_member(&[super_admin_role]),
    ];
    let hidden_category = discord.add_category_visible_to(management);
    let hidden_channel = discord.add_ticket_channel(Some(hidden_category));
    let panel = Panel::start_on(discord, |config| {
        config.bot.panel_super_admin_users = vec![super_admin];
        config.bot.panel_super_admin_roles = vec![super_admin_role];
    })
    .await;
    let open = panel.open_ticket(hidden_channel).await;
    let closed_in_hidden_category = panel
        .closed_ticket(Some(&hidden_category.to_string()))
        .await;
    let closed_in_unknown_category = panel.closed_ticket(None).await;
    let mut closed = vec![
        closed_in_hidden_category.clone(),
        closed_in_unknown_category.clone(),
    ];
    closed.sort();

    for (position, admin) in bot_admins.into_iter().enumerate() {
        for ticket in [
            &open,
            &closed_in_hidden_category,
            &closed_in_unknown_category,
        ] {
            assert_eq!(
                panel.read_ticket(admin, ticket).await,
                StatusCode::OK,
                "bot admin {position}"
            );
        }
        assert_eq!(panel.list_tickets(admin, 0).await, closed);
        assert_eq!(panel.list_tickets(admin, 1).await, vec![open.clone()]);
    }
    panel.db.cleanup().await;
}

#[tokio::test]
async fn manage_tickets_reads_closed_tickets_only_with_access_to_their_discord_category() {
    let panel = Panel::start().await;
    let support = panel.discord.add_role(Permissions::empty());
    let category = panel.discord.add_category_visible_to(support);
    let ticket = panel.closed_ticket(Some(&category.to_string())).await;
    let insider = panel.discord.add_member(&[support]);
    let outsider = panel.discord.add_member(&[]);
    panel.grant(insider, PanelPermission::ManageTickets).await;
    panel.grant(outsider, PanelPermission::ManageTickets).await;

    assert_eq!(panel.read_ticket(insider, &ticket).await, StatusCode::OK);
    assert_eq!(panel.list_tickets(insider, 0).await, vec![ticket.clone()]);
    assert_eq!(
        panel.read_ticket(outsider, &ticket).await,
        StatusCode::FORBIDDEN
    );
    assert!(panel.list_tickets(outsider, 0).await.is_empty());
    panel.db.cleanup().await;
}

#[tokio::test]
async fn access_to_a_discord_category_can_come_from_the_role_itself() {
    let panel = Panel::start().await;
    let support = panel.discord.add_role(Permissions::VIEW_CHANNEL);
    let category = panel.discord.add_category_without_overwrites();
    let ticket = panel
        .open_ticket(panel.discord.add_ticket_channel(Some(category)))
        .await;
    let supporter = panel.discord.add_member(&[support]);
    let outsider = panel.discord.add_member(&[]);
    panel.grant(supporter, PanelPermission::ManageTickets).await;
    panel.grant(outsider, PanelPermission::ManageTickets).await;

    assert_eq!(
        panel.read_ticket(outsider, &ticket).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(panel.read_ticket(supporter, &ticket).await, StatusCode::OK);
    panel.db.cleanup().await;
}
