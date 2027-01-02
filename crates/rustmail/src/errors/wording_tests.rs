use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;
use crate::test_support::*;
use regex::Regex;
use serde_json::{Value, json};
use serenity::all::{ChannelId, RoleId};
use std::sync::Arc;
use std::time::Duration;

const ORANGE: u32 = 0xe67e22;
const RED: u32 = 0xed4245;

macro_rules! wrapped_in_modmail_error {
    ($($variant:ident($error:ty)),+ $(,)?) => {
        $(impl From<$error> for ModmailError {
            fn from(error: $error) -> Self {
                ModmailError::$variant(error)
            }
        })+
    };
}

wrapped_in_modmail_error!(
    Database(DatabaseError),
    Discord(DiscordError),
    Command(CommandError),
    Thread(ThreadError),
    Message(MessageError),
    Permission(PermissionError),
);

fn config_in(language: Language) -> Config {
    let mut config = single_guild_config(1);
    config.language.default_language = language.code().to_string();
    config.error_handler = Some(Arc::new(ErrorHandler::with_language(language)));
    config
}

fn on_text() -> Surface {
    Surface::Text {
        prefix: "!".to_string(),
    }
}

async fn embed(error: &ModmailError, surface: &Surface, language: Language) -> Value {
    let notice = command_error_notice(error, surface, &config_in(language));
    look_of(&notice, language)
}

fn look_of(notice: &Notice, language: Language) -> Value {
    let message = serde_json::to_value(notice.to_message(language)).expect("message");
    message["embeds"][0].clone()
}

async fn assert_says(error: impl Into<ModmailError>, english: &str, french: &str) {
    let error = error.into();
    for (language, text) in [(Language::English, english), (Language::French, french)] {
        let embed = embed(&error, &on_text(), language).await;
        assert_eq!(embed["description"], json!(text), "{error}");
        assert_eq!(embed["color"], json!(ORANGE), "{error}");
    }
}

async fn assert_says_on_slash(error: impl Into<ModmailError>, english: &str) {
    let error = error.into();
    let embed = embed(&error, &Surface::Slash, Language::English).await;
    assert_eq!(embed["description"], json!(english), "{error}");
}

fn lena() -> String {
    "lena".to_string()
}

#[tokio::test]
async fn refusals_about_who_can_do_what() {
    assert_says(
        PermissionError::NotStaff,
        "**🚫 You do not have access to this command.**\nOnly the staff of this server can use it.",
        "**🚫 Vous n'avez pas accès à cette commande.**\nSeul le staff de ce serveur peut l'utiliser.",
    )
    .await;
    assert_says(
        PermissionError::NotTheAuthorOfTheReply,
        "**🚫 You did not write this reply.**\nOnly its author can edit it.",
        "**🚫 Vous n'avez pas écrit cette réponse.**\nSeul son auteur peut la modifier.",
    )
    .await;
    assert_says(
        CommandError::UnderMaintenance,
        "**🚫 The bot is under maintenance.**\nOnly bot admins can use it for now. Try again later.",
        "**🚫 Le bot est en maintenance.**\nSeuls les administrateurs du bot peuvent l'utiliser. Réessayez plus tard.",
    )
    .await;
    assert_says(
        CommandError::MaintenanceModeNotAllowed,
        "**🚫 Only bot admins can turn on maintenance mode.**\nAsk one of them to do it.",
        "**🚫 Seuls les administrateurs du bot peuvent activer le mode maintenance.**\nDemandez-le à l'un d'eux.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_the_state_of_a_ticket() {
    assert_says(
        ThreadError::NotAThreadChannel,
        "**🚫 This channel is not an open ticket.**\nRun this command in the channel of an open ticket.",
        "**🚫 Ce salon n'est pas un ticket ouvert.**\nLancez cette commande dans le salon d'un ticket ouvert.",
    )
    .await;
    assert_says(
        ThreadError::NotALeftoverChannel,
        "**🚫 This channel is not a ticket.**\nThis command only deletes channels left in the inbox category.",
        "**🚫 Ce salon n'est pas un ticket.**\nCette commande supprime seulement les salons restés dans la catégorie de réception.",
    )
    .await;
    assert_says(
        ThreadError::NotInTheInboxCategory,
        "**🚫 This channel is not in the inbox category.**\nMove it there, then try again.",
        "**🚫 Ce salon n'est pas dans la catégorie de réception.**\nDéplacez-le dans cette catégorie, puis réessayez.",
    )
    .await;
    assert_says(
        ThreadError::ActionInProgress,
        "**🚫 Another action is already in progress here.**\nWait for it to finish, then try again.",
        "**🚫 Une autre action est déjà en cours ici.**\nAttendez qu'elle se termine, puis réessayez.",
    )
    .await;
    assert_says(
        ThreadError::UserStillInServer,
        "**🚫 The user of this ticket is still in the server.**\nClose the ticket with `!close` instead.",
        "**🚫 L'utilisateur de ce ticket est toujours sur le serveur.**\nFermez plutôt le ticket avec `!close`.",
    )
    .await;
    assert_says(
        CommandError::TicketAlreadyTaken,
        "**🚫 You have already taken this ticket.**\nTo leave it to someone else, use `!release`.",
        "**🚫 Vous avez déjà pris en charge ce ticket.**\nPour le laisser à quelqu'un d'autre : `!release`.",
    )
    .await;
    assert_says(
        CommandError::TicketAlreadyReleased,
        "**🚫 Nobody has taken this ticket.**\nTo take it, use `!take`.",
        "**🚫 Personne n'a pris en charge ce ticket.**\nPour le prendre en charge : `!take`.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_closures_and_alerts() {
    let planned = CommandError::ClosureAlreadyScheduled {
        closes_in: Duration::from_secs(45 * 60),
    };
    assert_says(
        planned.clone(),
        "**🚫 This ticket is already scheduled to close in 45 minutes.**\nTo close it now, first cancel that closure with `!close cancel`.",
        "**🚫 La fermeture de ce ticket est déjà prévue dans 45 minutes.**\nPour le fermer maintenant, annulez d'abord cette fermeture avec `!close cancel`.",
    )
    .await;
    assert_says_on_slash(
        planned,
        "**🚫 This ticket is already scheduled to close in 45 minutes.**\nTo close it now, first cancel that closure with `/close cancel:true`.",
    )
    .await;
    assert_says(
        CommandError::NoScheduledClosure,
        "**🚫 This ticket has no scheduled closure.**\nThere is nothing to cancel.",
        "**🚫 Aucune fermeture n'est prévue pour ce ticket.**\nIl n'y a rien à annuler.",
    )
    .await;
    assert_says(
        CommandError::AlertDoesNotExist,
        "**🚫 You have no alert on this ticket.**\nThere is nothing to cancel.",
        "**🚫 Vous n'avez pas d'alerte sur ce ticket.**\nIl n'y a rien à annuler.",
    )
    .await;
    assert_says(
        CommandError::AlertAlreadySet,
        "**🚫 You already have an alert on this ticket.**\nYou will be pinged the next time the user writes.",
        "**🚫 Vous avez déjà une alerte sur ce ticket.**\nVous recevrez une mention au prochain message de l'utilisateur.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_the_user_of_a_ticket() {
    assert_says(
        ThreadError::UserNotInTheServer(lena()),
        "**🚫 lena left the server.**\nYou can still read this ticket, but nothing you send will reach them.",
        "**🚫 lena a quitté le serveur.**\nVous pouvez encore lire ce ticket, mais vos réponses n'arriveront plus.",
    )
    .await;
    assert_says(
        DiscordError::InvalidUserId(lena()),
        "**🚫 `lena` is not a user ID.**\nA user ID is a long number. Discord lets you copy it once developer mode is on.",
        "**🚫 `lena` n'est pas un identifiant d'utilisateur.**\nC'est un long nombre, que Discord permet de copier en mode développeur.",
    )
    .await;
    assert_says(
        DiscordError::UserNotFound,
        "**🚫 No Discord user has this ID.**\nCheck the ID, then try again.",
        "**🚫 Aucun utilisateur Discord n'a cet identifiant.**\nVérifiez l'identifiant, puis réessayez.",
    )
    .await;
    assert_says(
        DiscordError::UserIsABot,
        "**🚫 A ticket cannot be opened with a bot.**\nChoose a person instead.",
        "**🚫 Il est impossible d'ouvrir un ticket avec un bot.**\nChoisissez une personne.",
    )
    .await;
    assert_says(
        CommandError::UserAlreadyHasATicket {
            username: lena(),
            channel: ChannelId::new(42),
        },
        "**🚫 lena already has an open ticket.**\nContinue in <#42>.",
        "**🚫 lena a déjà un ticket ouvert.**\nContinuez dans <#42>.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_staff_replies() {
    assert_says(
        CommandError::SendDmFailed,
        "**🚫 The user did not receive your reply.**\nThey may have blocked the bot or turned off their direct messages.",
        "**🚫 L'utilisateur n'a pas reçu votre réponse.**\nIl a peut-être bloqué le bot ou désactivé ses messages privés.",
    )
    .await;
    assert_says(
        MessageError::NoStaffReplyNumbered(12),
        "**🚫 This ticket has no staff reply number 12.**\nThe number is written at the bottom of each staff reply.",
        "**🚫 Ce ticket n'a pas de réponse du staff numéro 12.**\nLe numéro est écrit en bas de chaque réponse du staff.",
    )
    .await;
    assert_says(
        MessageError::NotAStaffReply,
        "**🚫 This message is not a staff reply of this ticket.**\nOnly staff replies can be deleted with the bot.",
        "**🚫 Ce message n'est pas une réponse du staff de ce ticket.**\nSeules les réponses du staff peuvent être supprimées avec le bot.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_snippets_and_commands() {
    assert_says(
        CommandError::UnknownCommand("refnd".to_string()),
        "**🚫 There is no command named `refnd`.**\nSee them all with `!help`.",
        "**🚫 Aucune commande ne s'appelle `refnd`.**\nPour toutes les voir : `!help`.",
    )
    .await;
    assert_says(
        CommandError::SnippetNotFound("refnd".to_string()),
        "**🚫 There is no snippet named `refnd`.**\nSee them all with `!snippet list`.",
        "**🚫 Aucun snippet ne s'appelle `refnd`.**\nPour tous les voir : `!snippet list`.",
    )
    .await;
    assert_says(
        CommandError::SnippetAlreadyExists("hi".to_string()),
        "**🚫 There is already a snippet named `hi`.**\nChange it with `!snippet edit`, or choose another name.",
        "**🚫 Un snippet s'appelle déjà `hi`.**\nModifiez-le avec `!snippet edit`, ou choisissez un autre nom.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_reminders() {
    let role = || "Support".to_string();
    assert_says(
        CommandError::ReminderNotFound(12),
        "**🚫 There is no reminder number 12.**\nThe number is written at the bottom of the message that confirmed the reminder.",
        "**🚫 Il n'y a pas de rappel numéro 12.**\nLe numéro est écrit en bas du message qui a confirmé le rappel.",
    )
    .await;
    assert_says(
        CommandError::ReminderAlreadyCompleted(12),
        "**🚫 Reminder number 12 is already over.**\nIt was sent or cancelled, so there is nothing to cancel.",
        "**🚫 Le rappel numéro 12 est déjà terminé.**\nIl a été envoyé ou annulé, il n'y a donc rien à annuler.",
    )
    .await;
    assert_says(
        CommandError::ReminderAlreadySubscribed(role()),
        "**🚫 You already get the reminders for Support.**\nTo stop them, use `!remind unsubscribe Support`.",
        "**🚫 Vous recevez déjà les rappels de Support.**\nPour ne plus les recevoir : `!remind unsubscribe Support`.",
    )
    .await;
    assert_says_on_slash(
        CommandError::ReminderAlreadySubscribed(role()),
        "**🚫 You already get the reminders for Support.**\nTo stop them, use `/reminder_subscription action:unsubscribe role:Support`.",
    )
    .await;
    assert_says(
        CommandError::ReminderAlreadyUnsubscribed(role()),
        "**🚫 You already stopped the reminders for Support.**\nTo get them again, use `!remind subscribe Support`.",
        "**🚫 Vous ne recevez déjà plus les rappels de Support.**\nPour les recevoir de nouveau : `!remind subscribe Support`.",
    )
    .await;
    assert_says(
        CommandError::ReminderRoleRequired(role()),
        "**🚫 You do not have the role Support.**\nOnly its members get its reminders.",
        "**🚫 Vous n'avez pas le rôle Support.**\nSeuls ses membres reçoivent ses rappels.",
    )
    .await;
    assert_says(
        CommandError::ReminderRoleNotFound(role()),
        "**🚫 No role of this server matches `Support`.**\nCheck its name, or mention the role.",
        "**🚫 Aucun rôle de ce serveur ne correspond à `Support`.**\nVérifiez son nom, ou mentionnez le rôle.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_the_access_of_a_role() {
    let role = RoleId::new(7);
    assert_says(
        CommandError::StaffRoleIsEveryone { removing: false },
        "**🚫 Access to a ticket cannot be given to everyone.**\nChoose another role, or a member.",
        "**🚫 L'accès à un ticket ne peut pas être donné à tout le monde.**\nChoisissez un autre rôle, ou un membre.",
    )
    .await;
    assert_says(
        CommandError::StaffRoleIsEveryone { removing: true },
        "**🚫 Access to a ticket cannot be taken away from everyone.**\nChoose another role, or a member.",
        "**🚫 L'accès à un ticket ne peut pas être retiré à tout le monde.**\nChoisissez un autre rôle, ou un membre.",
    )
    .await;
    assert_says(
        CommandError::StaffRoleHasNoMembers(role),
        "**🚫 Nobody has the role <@&7>.**\nChoose another role, or a member.",
        "**🚫 Personne n'a le rôle <@&7>.**\nChoisissez un autre rôle, ou un membre.",
    )
    .await;
    assert_says(
        CommandError::StaffRoleTooLarge {
            role,
            count: 80,
            max: 50,
        },
        "**🚫 <@&7> has 80 members, and the limit is 50.**\nChoose a smaller role, or name the members one by one.",
        "**🚫 <@&7> compte 80 membres, et la limite est de 50.**\nChoisissez un rôle plus petit, ou indiquez les membres un par un.",
    )
    .await;
}

#[tokio::test]
async fn refusals_about_categories() {
    let name = || "Billing".to_string();
    assert_says(
        CommandError::TicketCategoryNotFound(name()),
        "**🚫 There is no category named `Billing`.**\nSee them all with `!category list`.",
        "**🚫 Aucune catégorie ne s'appelle `Billing`.**\nPour toutes les voir : `!category list`.",
    )
    .await;
    assert_says(
        CommandError::TicketCategoryAlreadyExists(name()),
        "**🚫 There is already a category named `Billing`.**\nChoose another name.",
        "**🚫 Une catégorie s'appelle déjà `Billing`.**\nChoisissez un autre nom.",
    )
    .await;
    assert_says(
        CommandError::TooManyEnabledTicketCategories { max: 24 },
        "**🚫 No more than 24 categories can be enabled.**\nDisable one with `!category disable`, then try again.",
        "**🚫 Il ne peut pas y avoir plus de 24 catégories activées.**\nDésactivez-en une avec `!category disable`, puis réessayez.",
    )
    .await;
    assert_says(
        ThreadError::DiscordCategoryNotFound(name()),
        "**🚫 No Discord category matches `Billing`.**\nCheck its name, then try again.",
        "**🚫 Aucune catégorie Discord ne correspond à `Billing`.**\nVérifiez son nom, puis réessayez.",
    )
    .await;
    assert_says(
        DiscordError::CategoryFull,
        "**🚫 This Discord category is full.**\nChoose another one, or delete some of its channels.",
        "**🚫 Cette catégorie Discord est pleine.**\nChoisissez-en une autre, ou supprimez quelques-uns de ses salons.",
    )
    .await;
}

#[tokio::test]
async fn a_reminder_time_skipped_by_a_clock_change_is_refused() {
    assert_says(
        CommandError::TimeSkippedByClockChange,
        "**🚫 This time does not exist today, because the clocks change.**\nChoose another time.",
        "**🚫 Cette heure n'existe pas aujourd'hui, à cause du changement d'heure.**\nChoisissez une autre heure.",
    )
    .await;
}

#[tokio::test]
async fn the_cause_of_an_unexpected_error_never_reaches_discord() {
    const CAUSE: &str = "SqliteFailure: UNIQUE constraint failed";
    let cause = || CAUSE.to_string();
    let unexpected: [ModmailError; 12] = [
        DatabaseError::ConnectionFailed.into(),
        DatabaseError::QueryFailed(cause()).into(),
        DatabaseError::NotFound(cause()).into(),
        DiscordError::ApiError(cause()).into(),
        DiscordError::ShardManagerNotFound.into(),
        CommandError::Unreadable.into(),
        MessageError::NoDirectMessage.into(),
        MessageError::MessageNotFound(cause()).into(),
        MessageError::EditFailed(cause()).into(),
        MessageError::DmAccessFailed(cause()).into(),
        ModmailError::Config(ConfigError::ParseError(cause())),
        ModmailError::Generic(cause()),
    ];
    let sentences = [
        (
            Language::English,
            "**❌ Something went wrong, and the command did not finish.**\nTry again. If it happens again, give this code to the person who runs the bot.",
        ),
        (
            Language::French,
            "**❌ Un problème est survenu, et la commande n'a pas abouti.**\nRéessayez. Si cela se reproduit, donnez ce code à la personne qui gère le bot.",
        ),
    ];

    for error in unexpected {
        for (language, sentence) in sentences {
            let embed = embed(&error, &Surface::Slash, language).await;
            assert_eq!(embed["description"], json!(sentence), "{error}");
            assert_eq!(embed["color"], json!(RED));
            assert!(!embed.to_string().contains(CAUSE));
        }
    }
}

fn assert_tells_the_user(undelivered: Undelivered, colour: u32, english: &str, french: &str) {
    const NEVER_SHOWN_TO_USERS: &str = r"(?i)\b(commands?|commandes?|roles?|rôles?|settings?|config\w*|réglages?|staff)\b|[!/][a-z]";
    let never_shown = Regex::new(NEVER_SHOWN_TO_USERS).expect("pattern");
    for (language, text) in [(Language::English, english), (Language::French, french)] {
        let embed = look_of(&undelivered.notice(), language);
        assert_eq!(embed["description"], json!(text), "{undelivered:?}");
        assert_eq!(embed["color"], json!(colour), "{undelivered:?}");
        assert!(!never_shown.is_match(text), "{text}");
    }
}

#[test]
fn a_user_reads_why_their_message_was_refused() {
    assert_tells_the_user(
        Undelivered::UnderMaintenance,
        ORANGE,
        "**🚫 Your message was not sent: support is under maintenance.**\nSend it again later.",
        "**🚫 Votre message n'a pas été envoyé : le support est en maintenance.**\nRenvoyez-le plus tard.",
    );
    assert_tells_the_user(
        Undelivered::OutsideTheCommunity,
        ORANGE,
        "**🚫 Your message did not reach the team.**\nOnly members of the server can open a ticket.",
        "**🚫 Votre message n'est pas parvenu à l'équipe.**\nSeuls les membres du serveur peuvent ouvrir un ticket.",
    );
    assert_tells_the_user(
        Undelivered::FileTooLarge { max_megabytes: 8 },
        ORANGE,
        "**🚫 Your message was not sent: a file is over 8 MB.**\nSend a smaller file, or a link to it.",
        "**🚫 Votre message n'a pas été envoyé : un fichier dépasse 8 Mo.**\nEnvoyez un fichier plus petit, ou un lien.",
    );
    assert_tells_the_user(
        Undelivered::NeitherTextNorFile,
        ORANGE,
        "**🚫 Your message was not sent: it has no text and no file.**\nWrite some text instead. Stickers, polls and forwarded messages are not passed on.",
        "**🚫 Votre message n'a pas été envoyé : il n'a ni texte ni fichier.**\nÉcrivez plutôt un texte. Les autocollants, les sondages et les messages transférés ne sont pas transmis.",
    );
}

#[test]
fn a_user_never_reads_why_rustmail_failed() {
    let cause = "Missing Permissions".to_string();
    let undelivered = || Undelivered::Failed(DiscordError::ApiError(cause.clone()).into());

    assert_tells_the_user(
        undelivered(),
        RED,
        "**❌ Your message did not reach the team.**\nSend it again in a few minutes. If it happens again, give this code to the team.",
        "**❌ Votre message n'est pas parvenu à l'équipe.**\nRenvoyez-le dans quelques minutes. Si cela se reproduit, donnez ce code à l'équipe.",
    );
    let embed = look_of(&undelivered().notice(), Language::English);
    assert!(!embed.to_string().contains(&cause));
}
