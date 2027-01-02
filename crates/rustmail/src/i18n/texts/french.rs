use super::Text;
use super::markup::{bold, code, numeric_date};
use super::time_units::{TimeUnit, two_largest_units};
use serenity::all::Mentionable;
use std::time::Duration;

pub fn write(text: &Text) -> String {
    match text {
        Text::TicketWillClose { delay } => {
            format!("Ce ticket sera fermé dans {}.", duration(*delay))
        }
        Text::ReplacesClosure { planned_in } => format!(
            "Remplace la fermeture prévue dans {}.",
            duration(*planned_in)
        ),
        Text::PastTickets { count, username } => format!(
            "{} de {}",
            counted(*count, "ancien ticket", "anciens tickets"),
            bold(username)
        ),
        Text::PastTicket { number, opened_at } => {
            format!("Ticket {number}, ouvert le {}", numeric_date(opened_at))
        }
        Text::NextPage => "Page suivante".to_string(),
        Text::RoleMembersAdded { added, total, role } => format!(
            "{added} des {} de {} {} maintenant accès à ce ticket.",
            counted(*total, "membre", "membres"),
            role.mention(),
            plural(*added, "a", "ont")
        ),
        Text::MembersNotAdded { count } => format!(
            "{} {}",
            counted(*count, "membre", "membres"),
            plural(
                *count,
                "n'a pas pu être ajouté. Réessayez avec son nom.",
                "n'ont pas pu être ajoutés. Réessayez avec leurs noms."
            )
        ),
        Text::UserLeft { username } => format!("{} a quitté le serveur.", bold(username)),
        Text::AnswersWillNotArrive => {
            "Vous pouvez encore lire ce ticket, mais vos réponses n'arriveront plus.".to_string()
        }
        Text::KeepOpen => "Laisser ouvert".to_string(),
        Text::Close => "Fermer".to_string(),
        Text::NotADuration { typed } => format!("{} n'est pas une durée.", code(typed)),
        Text::DurationFormat => "un nombre suivi de `s`, `m`, `h` ou `d`".to_string(),
        Text::NoSnippetNamed { key } => format!("Aucun snippet ne s'appelle {}.", code(key)),
        Text::SeeEverySnippet { command } => format!("Pour tous les voir : {}.", code(command)),
        Text::CommandDidNotFinish => {
            "Un problème est survenu, et la commande n'a pas abouti.".to_string()
        }
        Text::TryAgainOrGiveCode => {
            "Réessayez. Si cela se reproduit, donnez ce code à la personne qui gère le bot."
                .to_string()
        }
        Text::RequestDidNotFinish => {
            "Un problème est survenu, et votre demande n'a pas abouti.".to_string()
        }
        Text::CommandIsForStaff => "Vous n'avez pas accès à cette commande.".to_string(),
        Text::OnlyStaffCanRunCommands => "Seul le staff de ce serveur peut l'utiliser.".to_string(),
        Text::NoCommandNamed { name } => {
            format!("Aucune commande ne s'appelle {}.", code(name))
        }
        Text::SeeEveryCommand { command } => {
            format!("Pour toutes les voir : {}.", code(command))
        }
        Text::UnderMaintenance => "Le bot est en maintenance.".to_string(),
        Text::OnlyBotAdminsDuringMaintenance => {
            "Seuls les administrateurs du bot peuvent l'utiliser. Réessayez plus tard.".to_string()
        }
        Text::OnlyBotAdminsStartMaintenance => {
            "Seuls les administrateurs du bot peuvent activer le mode maintenance.".to_string()
        }
        Text::AskABotAdmin => "Demandez-le à l'un d'eux.".to_string(),
        Text::NotAnOpenTicket => "Ce salon n'est pas un ticket ouvert.".to_string(),
        Text::RunInAnOpenTicket => {
            "Lancez cette commande dans le salon d'un ticket ouvert.".to_string()
        }
        Text::NotATicket => "Ce salon n'est pas un ticket.".to_string(),
        Text::OnlyLeftoverChannelsAreDeleted => {
            "Cette commande supprime seulement les salons restés dans la catégorie de réception."
                .to_string()
        }
        Text::NotInInboxCategory => {
            "Ce salon n'est pas dans la catégorie de réception.".to_string()
        }
        Text::MoveToInboxCategory => {
            "Déplacez-le dans cette catégorie, puis réessayez.".to_string()
        }
        Text::ActionInProgress => "Une autre action est déjà en cours ici.".to_string(),
        Text::WaitThenTryAgain => "Attendez qu'elle se termine, puis réessayez.".to_string(),
        Text::NotAUserId { typed } => {
            format!("{} n'est pas un identifiant d'utilisateur.", code(typed))
        }
        Text::WhereToFindAUserId => {
            "C'est un long nombre, que Discord permet de copier en mode développeur.".to_string()
        }
        Text::NoUserWithThisId => "Aucun utilisateur Discord n'a cet identifiant.".to_string(),
        Text::CheckTheUserId => "Vérifiez l'identifiant, puis réessayez.".to_string(),
        Text::NoTicketWithABot => "Il est impossible d'ouvrir un ticket avec un bot.".to_string(),
        Text::ChooseAPerson => "Choisissez une personne.".to_string(),
        Text::UserAlreadyHasATicket { username } => {
            format!("{} a déjà un ticket ouvert.", bold(username))
        }
        Text::ContinueInTicket { channel } => {
            format!("Continuez dans {}.", channel.mention())
        }
        Text::UserStillInServer => {
            "L'utilisateur de ce ticket est toujours sur le serveur.".to_string()
        }
        Text::CloseInstead { command } => {
            format!("Fermez plutôt le ticket avec {}.", code(command))
        }
        Text::ClosureAlreadyScheduled { closes_in } => {
            format!(
                "La fermeture de ce ticket est déjà prévue dans {}.",
                duration(*closes_in)
            )
        }
        Text::CancelTheClosureFirst { command } => {
            format!(
                "Pour le fermer maintenant, annulez d'abord cette fermeture avec {}.",
                code(command)
            )
        }
        Text::NoScheduledClosure => "Aucune fermeture n'est prévue pour ce ticket.".to_string(),
        Text::NothingToCancel => "Il n'y a rien à annuler.".to_string(),
        Text::TicketAlreadyTaken => "Vous avez déjà pris en charge ce ticket.".to_string(),
        Text::ReleaseTheTicket { command } => {
            format!("Pour le laisser à quelqu'un d'autre : {}.", code(command))
        }
        Text::TicketNotTaken => "Personne n'a pris en charge ce ticket.".to_string(),
        Text::TakeTheTicket { command } => {
            format!("Pour le prendre en charge : {}.", code(command))
        }
        Text::ReplyNotReceived => "L'utilisateur n'a pas reçu votre réponse.".to_string(),
        Text::UserMayRefuseMessages => {
            "Il a peut-être bloqué le bot ou désactivé ses messages privés.".to_string()
        }
        Text::NoStaffReplyNumbered { number } => {
            format!("Ce ticket n'a pas de réponse du staff numéro {number}.")
        }
        Text::CheckTheReplyNumber => {
            "Le numéro est écrit en bas de chaque réponse du staff.".to_string()
        }
        Text::NotAStaffReply => {
            "Ce message n'est pas une réponse du staff de ce ticket.".to_string()
        }
        Text::OnlyStaffRepliesCanBeDeleted => {
            "Seules les réponses du staff peuvent être supprimées avec le bot.".to_string()
        }
        Text::NotYourReply => "Vous n'avez pas écrit cette réponse.".to_string(),
        Text::OnlyItsAuthorCanEditIt => "Seul son auteur peut la modifier.".to_string(),
        Text::NoAlert => "Vous n'avez pas d'alerte sur ce ticket.".to_string(),
        Text::AlertAlreadySet => "Vous avez déjà une alerte sur ce ticket.".to_string(),
        Text::AlertWillPing => {
            "Vous recevrez une mention au prochain message de l'utilisateur.".to_string()
        }
        Text::SnippetAlreadyExists { key } => {
            format!("Un snippet s'appelle déjà {}.", code(key))
        }
        Text::EditItOrChooseAnotherName { command } => {
            format!(
                "Modifiez-le avec {}, ou choisissez un autre nom.",
                code(command)
            )
        }
        Text::NoReminderNumbered { number } => {
            format!("Il n'y a pas de rappel numéro {number}.")
        }
        Text::CheckTheReminderNumber => {
            "Le numéro est écrit en bas du message qui a confirmé le rappel.".to_string()
        }
        Text::ReminderIsOver { number } => {
            format!("Le rappel numéro {number} est déjà terminé.")
        }
        Text::ReminderWasSentOrCancelled => {
            "Il a été envoyé ou annulé, il n'y a donc rien à annuler.".to_string()
        }
        Text::AlreadyGetsReminders { role } => {
            format!("Vous recevez déjà les rappels de {}.", bold(role))
        }
        Text::StopReminders { command } => {
            format!("Pour ne plus les recevoir : {}.", code(command))
        }
        Text::AlreadyStoppedReminders { role } => {
            format!("Vous ne recevez déjà plus les rappels de {}.", bold(role))
        }
        Text::GetReminders { command } => {
            format!("Pour les recevoir de nouveau : {}.", code(command))
        }
        Text::RoleNotHeld { role } => {
            format!("Vous n'avez pas le rôle {}.", bold(role))
        }
        Text::OnlyItsMembersGetReminders => "Seuls ses membres reçoivent ses rappels.".to_string(),
        Text::NoRoleMatches { typed } => {
            format!("Aucun rôle de ce serveur ne correspond à {}.", code(typed))
        }
        Text::CheckTheRoleName => "Vérifiez son nom, ou mentionnez le rôle.".to_string(),
        Text::EveryoneCannotGetAccess => {
            "L'accès à un ticket ne peut pas être donné à tout le monde.".to_string()
        }
        Text::EveryoneCannotLoseAccess => {
            "L'accès à un ticket ne peut pas être retiré à tout le monde.".to_string()
        }
        Text::NobodyHasThisRole { role } => {
            format!("Personne n'a le rôle {}.", role.mention())
        }
        Text::ChooseAnotherRoleOrAMember => "Choisissez un autre rôle, ou un membre.".to_string(),
        Text::TooManyMembersInRole { role, count, max } => {
            format!(
                "{} compte {}, et la limite est de {max}.",
                role.mention(),
                counted(*count, "membre", "membres")
            )
        }
        Text::ChooseASmallerRoleOrMembers => {
            "Choisissez un rôle plus petit, ou indiquez les membres un par un.".to_string()
        }
        Text::NoCategoryNamed { name } => {
            format!("Aucune catégorie ne s'appelle {}.", code(name))
        }
        Text::SeeEveryCategory { command } => {
            format!("Pour toutes les voir : {}.", code(command))
        }
        Text::CategoryAlreadyExists { name } => {
            format!("Une catégorie s'appelle déjà {}.", code(name))
        }
        Text::ChooseAnotherName => "Choisissez un autre nom.".to_string(),
        Text::TooManyEnabledCategories { max } => {
            format!("Il ne peut pas y avoir plus de {max} catégories activées.")
        }
        Text::DisableACategory { command } => {
            format!("Désactivez-en une avec {}, puis réessayez.", code(command))
        }
        Text::NoDiscordCategoryMatches { typed } => {
            format!("Aucune catégorie Discord ne correspond à {}.", code(typed))
        }
        Text::CheckTheDiscordCategory => "Vérifiez son nom, puis réessayez.".to_string(),
        Text::DiscordCategoryIsFull => "Cette catégorie Discord est pleine.".to_string(),
        Text::ChooseAnotherOrFreeUpSpace => {
            "Choisissez-en une autre, ou supprimez quelques-uns de ses salons.".to_string()
        }
        Text::MessageDidNotReachTheTeam => {
            "Votre message n'est pas parvenu à l'équipe.".to_string()
        }
        Text::OnlyMembersCanOpenATicket => {
            "Seuls les membres du serveur peuvent ouvrir un ticket.".to_string()
        }
        Text::Expected { what } => format!("Attendu : {}", write(what)),
        Text::Usage { usage } => format!("Utilisation : {}", code(usage)),
        Text::Example { example } => format!("Exemple : {}", code(example)),
        Text::ReferenceCode { code } => format!("Code {code}"),
    }
}

fn plural<'a>(count: u64, one: &'a str, other: &'a str) -> &'a str {
    if count < 2 { one } else { other }
}

fn counted(count: u64, one: &str, other: &str) -> String {
    format!("{count} {}", plural(count, one, other))
}

fn duration(duration: Duration) -> String {
    two_largest_units(duration)
        .into_iter()
        .map(|(amount, unit)| match unit {
            TimeUnit::Day => counted(amount, "jour", "jours"),
            TimeUnit::Hour => counted(amount, "heure", "heures"),
            TimeUnit::Minute => counted(amount, "minute", "minutes"),
            TimeUnit::Second => counted(amount, "seconde", "secondes"),
        })
        .collect::<Vec<_>>()
        .join(" et ")
}
