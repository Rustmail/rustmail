use super::Text;
use super::markup::{alternatives, bold, code, numeric_date};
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
        Text::CloseSilently => "fermer sans prévenir l'utilisateur".to_string(),
        Text::CancelTheClosure => "annuler la fermeture programmée".to_string(),
        Text::MissingArgument { name } => format!("Il manque l'argument {}.", code(name)),
        Text::OnlyOneDuration => "Une seule durée peut être donnée.".to_string(),
        Text::NotATime { typed } => format!("{} n'est pas une heure.", code(typed)),
        Text::NotAValidNumber { typed } => format!("{} n'est pas un nombre valide.", code(typed)),
        Text::NumberTooLow { typed } => format!("{} est trop petit.", code(typed)),
        Text::NotAMemberOrRole { typed } => {
            format!("{} n'est ni un membre ni un rôle.", code(typed))
        }
        Text::NotARole { typed } => format!("{} n'est pas un rôle.", code(typed)),
        Text::NotADiscordCategoryId { typed } => format!(
            "{} n'est pas l'identifiant d'une catégorie Discord.",
            code(typed)
        ),
        Text::NotAStatus { typed } => format!("{} n'est pas un statut.", code(typed)),
        Text::NotASnippetKey { typed } => {
            format!("{} ne peut pas être la clé d'un snippet.", code(typed))
        }
        Text::SnippetContentTooLong => "Le contenu est trop long.".to_string(),
        Text::NoSubcommandNamed { name } => {
            format!("Aucune sous-commande ne s'appelle {}.", code(name))
        }
        Text::NotUnderstood { typed } => format!("{} n'a pas été compris.", code(typed)),
        Text::TimeSkippedByClockChange => {
            "Cette heure n'existe pas aujourd'hui, à cause du changement d'heure.".to_string()
        }
        Text::ChooseAnotherTime => "Choisissez une autre heure.".to_string(),
        Text::NothingToSend => "Il n'y a rien à envoyer.".to_string(),
        Text::OneOf { choices } => alternatives(choices, "ou"),
        Text::NothingOr { keyword } => format!("rien, ou {}", code(keyword)),
        Text::CancelTheAlert => "annuler l'alerte".to_string(),
        Text::UserIdOrMention => "un identifiant d'utilisateur ou une mention".to_string(),
        Text::MemberOrRole => {
            "un membre ou un rôle, par son identifiant ou une mention".to_string()
        }
        Text::RoleIdOrMention => "un rôle, par son identifiant ou une mention".to_string(),
        Text::RoleNameOrMention => "le nom d'un rôle, ou une mention".to_string(),
        Text::OneOfYourRoles => "l'un de vos rôles".to_string(),
        Text::BannedUser => "un identifiant, une mention ou un nom d'utilisateur".to_string(),
        Text::StaffReplyNumber => "le numéro écrit en bas de la réponse du staff".to_string(),
        Text::NewReplyContent => "le nouveau texte de la réponse du staff".to_string(),
        Text::ReplyContent => "le texte à envoyer".to_string(),
        Text::ReplyFile => "un fichier à envoyer".to_string(),
        Text::HideYourName => "cacher votre nom à l'utilisateur".to_string(),
        Text::MessageSnippetOrFile => "un message, un snippet ou un fichier".to_string(),
        Text::TypedReplyContent => {
            "un texte, un snippet écrit `{{clé}}`, ou un fichier joint".to_string()
        }
        Text::CommandName => "le nom d'une commande".to_string(),
        Text::TicketLabel => "un libellé pour ce ticket, ou rien pour l'enlever".to_string(),
        Text::TimeOfDay => "une heure et ses minutes, de `00:00` à `23:59`".to_string(),
        Text::RolesToRemind => "les rôles à mentionner, séparés par des virgules".to_string(),
        Text::ReminderContent => "le texte du rappel".to_string(),
        Text::ReminderNumber => {
            "le numéro écrit en bas du message qui a confirmé le rappel".to_string()
        }
        Text::SnippetKey => "la clé du snippet : lettres, chiffres, `-` et `_`".to_string(),
        Text::SnippetKeyOrOneOf { choices } => {
            format!("la clé d'un snippet, ou {}", alternatives(choices, "ou"))
        }
        Text::SnippetContent { max } => format!("le texte du snippet, {max} caractères au plus"),
        Text::DiscordCategoryName => "le nom d'une catégorie Discord".to_string(),
        Text::DiscordCategoryId => "l'identifiant d'une catégorie Discord".to_string(),
        Text::CategoryName => "le nom de la catégorie".to_string(),
        Text::CurrentCategoryName => "le nom actuel de la catégorie".to_string(),
        Text::NewCategoryName => "le nouveau nom de la catégorie".to_string(),
        Text::CategoryDescription => "une courte phrase sur la catégorie".to_string(),
        Text::CategoryEmoji => "un emoji pour le bouton de la catégorie".to_string(),
        Text::CategoryPosition => {
            "la place de la catégorie dans la liste, en nombre entier".to_string()
        }
        Text::SecondsAtLeast { min } => format!("un nombre de secondes, {min} ou plus"),
        Text::ExampleReply => "Votre remboursement est en route.".to_string(),
        Text::ExampleFile => "reçu.png".to_string(),
        Text::ExampleReminder => "Rappeler le client".to_string(),
        Text::ExampleKeyword => "remboursement".to_string(),
        Text::ExampleCategory => "Facturation".to_string(),
        Text::ExampleNewCategory => "Paiements".to_string(),
        Text::ExampleCategoryDescription => "Factures et remboursements".to_string(),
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
        Text::TheTeamOpenedATicket => "L'équipe a ouvert un ticket avec vous.".to_string(),
        Text::WriteHereToAnswer => "Écrivez ici pour répondre.".to_string(),
        Text::WhatIsYourTicketAbout => "De quoi parle votre ticket ?".to_string(),
        Text::WithoutAChoice { delay } => format!(
            "Si vous ne choisissez rien d'ici {}, votre ticket est envoyé dans {}.",
            duration(*delay),
            bold(&write(&Text::GeneralCategory))
        ),
        Text::GeneralCategory => "Général".to_string(),
        Text::WordsOfTheOwner { words } => words.clone(),
        Text::MessageDidNotReachTheTeam => {
            "Votre message n'est pas parvenu à l'équipe.".to_string()
        }
        Text::SendItAgainOrGiveCode => {
            "Renvoyez-le dans quelques minutes. Si cela se reproduit, donnez ce code à l'équipe."
                .to_string()
        }
        Text::MessageNotSentDuringMaintenance => {
            "Votre message n'a pas été envoyé : le support est en maintenance.".to_string()
        }
        Text::SendItAgainLater => "Renvoyez-le plus tard.".to_string(),
        Text::MessageNotSentWithALargeFile { max_megabytes } => {
            format!("Votre message n'a pas été envoyé : un fichier dépasse {max_megabytes} Mo.")
        }
        Text::SendASmallerFile => "Envoyez un fichier plus petit, ou un lien.".to_string(),
        Text::MessageNotSentWithoutTextOrFile => {
            "Votre message n'a pas été envoyé : il n'a ni texte ni fichier.".to_string()
        }
        Text::WriteWordsInstead => {
            "Écrivez plutôt un texte. Les autocollants, les sondages et les messages \
             transférés ne sont pas transmis."
                .to_string()
        }
        Text::OnlyMembersCanOpenATicket => {
            "Seuls les membres du serveur peuvent ouvrir un ticket.".to_string()
        }
        Text::TakesThisTicket => {
            "Prend en charge ce ticket. Son salon prend votre nom.".to_string()
        }
        Text::ReleasesThisTicket => {
            "Libère ce ticket, pour que quelqu'un d'autre le prenne en charge.".to_string()
        }
        Text::ShowsTheResponseTime => {
            "Affiche le temps de réponse du bot et de Discord.".to_string()
        }
        Text::ShowsTheVersion => "Affiche la version de Rustmail.".to_string(),
        Text::ShowsTheUserId => "Affiche l'identifiant de l'utilisateur de ce ticket.".to_string(),
        Text::RecoversMissedMessages => {
            "Ajoute à leurs tickets les messages que le bot a manqués. Le bot le fait \
             aussi à son démarrage."
                .to_string()
        }
        Text::DeletesALeftoverChannel => {
            "Supprime le salon d'un ticket dont l'utilisateur a quitté le serveur, ou \
             un salon resté dans la catégorie de réception."
                .to_string()
        }
        Text::ClosesThisTicket => "Ferme ce ticket, tout de suite ou après un délai.".to_string(),
        Text::AlertsYou => {
            "Vous mentionne la prochaine fois que l'utilisateur de ce ticket écrit.".to_string()
        }
        Text::ShowsABannedUser => {
            "Affiche ce qui a été enregistré au bannissement d'un utilisateur, comme \
             ses rôles et la raison."
                .to_string()
        }
        Text::DeletesAStaffReply => {
            "Supprime une réponse du staff dans ce ticket, et chez l'utilisateur aussi.".to_string()
        }
        Text::EditsAStaffReply => {
            "Modifie le texte d'une réponse du staff dans ce ticket, et chez \
             l'utilisateur aussi."
                .to_string()
        }
        Text::ExplainsCommands => "Liste toutes les commandes, ou en explique une.".to_string(),
        Text::ListsPastTickets => {
            "Liste les anciens tickets d'un utilisateur, ou de l'utilisateur de ce ticket."
                .to_string()
        }
        Text::MovesThisTicket => "Déplace ce ticket dans une autre catégorie Discord.".to_string(),
        Text::OpensATicket => "Ouvre un ticket avec un utilisateur.".to_string(),
        Text::LabelsThisTicket => "Ajoute un libellé au nom de ce salon, ou l'enlève.".to_string(),
        Text::ChangesTheStatus => {
            "Change le statut du bot. Seuls les administrateurs du bot peuvent \
             choisir `maintenance`."
                .to_string()
        }
        Text::GivesAccess => {
            "Donne accès à ce ticket à un membre, ou à tous les membres d'un rôle.".to_string()
        }
        Text::TakesAccessAway => {
            "Retire l'accès à ce ticket à un membre, ou à tous les membres d'un rôle.".to_string()
        }
        Text::CancelsAReminder => "Annule un rappel.".to_string(),
        Text::TurnsRemindersOnOrOff => {
            "Active ou désactive les rappels pour l'un de vos rôles.".to_string()
        }
        Text::SetsAReminder => {
            "Vous mentionne, ou les membres de certains rôles, dans ce ticket à une \
             heure donnée. Une heure déjà passée vaut pour demain."
                .to_string()
        }
        Text::TurnsRemindersBackOn => "Réactive les rappels pour l'un de vos rôles.".to_string(),
        Text::TurnsRemindersOff => "Désactive les rappels pour l'un de vos rôles.".to_string(),
        Text::SendsAStaffReply => {
            "Envoie une réponse du staff à l'utilisateur de ce ticket.".to_string()
        }
        Text::SendsAnAnonymousReply => {
            "Envoie une réponse du staff qui cache votre nom à l'utilisateur de ce ticket."
                .to_string()
        }
        Text::CreatesASnippet => "Crée un snippet.".to_string(),
        Text::ListsSnippets => "Liste tous les snippets.".to_string(),
        Text::ShowsASnippet => "Affiche un snippet.".to_string(),
        Text::EditsASnippet => "Modifie le contenu d'un snippet.".to_string(),
        Text::DeletesASnippet => "Supprime un snippet.".to_string(),
        Text::SendsASnippet => "Envoie un snippet à l'utilisateur de ce ticket.".to_string(),
        Text::CreatesACategory => "Crée une catégorie.".to_string(),
        Text::ListsCategories => "Liste toutes les catégories.".to_string(),
        Text::RenamesACategory => "Renomme une catégorie.".to_string(),
        Text::ReordersACategory => "Change la place d'une catégorie dans la liste.".to_string(),
        Text::DeletesACategory => "Supprime une catégorie.".to_string(),
        Text::OffersACategory => "Propose une catégorie aux utilisateurs.".to_string(),
        Text::StopsOfferingACategory => {
            "Arrête de proposer une catégorie aux utilisateurs.".to_string()
        }
        Text::LimitsTheChoiceTime => {
            "Règle le temps laissé aux utilisateurs pour choisir une catégorie.".to_string()
        }
        Text::AsksForACategory => "Demande aux utilisateurs de choisir une catégorie.".to_string(),
        Text::StopsAskingForACategory => {
            "Arrête de demander aux utilisateurs de choisir une catégorie.".to_string()
        }
        Text::PingsARoleForACategory => {
            "Mentionne un rôle quand un ticket s'ouvre dans une catégorie.".to_string()
        }
        Text::StopsPingingARoleForACategory => {
            "Arrête de mentionner un rôle à l'ouverture des tickets d'une catégorie.".to_string()
        }
        Text::ListsTheRolesOfACategory => {
            "Liste les rôles mentionnés pour une catégorie.".to_string()
        }
        Text::RemovesTheRolesOfACategory => {
            "Arrête de mentionner tous les rôles d'une catégorie.".to_string()
        }
        Text::Commands => "Commandes".to_string(),
        Text::SameNameOnBothSurfaces => {
            "Presque toutes existent en commande texte et en commande slash, sous le \
             même nom."
                .to_string()
        }
        Text::ExplainOneCommand { command } => {
            format!("Pour en savoir plus sur l'une d'elles : {}.", code(command))
        }
        Text::AlsoWritten { command } => format!("Plus court : {}", code(command)),
        Text::Explained { written, meaning } => format!("{} : {}", code(written), write(meaning)),
        Text::SuchAs { expected, example } => {
            format!("{}, par exemple {}", write(expected), code(example))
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
