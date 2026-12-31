# What Discord and serenity allow for Triggers and Inputs

Checked on 2026-12-31.

Discord facts come from its official documentation. serenity facts come from the source of version 0.12.5. "Tested" means a small program fed sample payloads to serenity 0.12.5, or recorded the requests it sends to a fake local server. Nothing was tested against Discord itself.

## What this means for the design

- **A form must be the first response to an interaction.** Rustmail defers every slash command before running it, so a Trigger that opens a modal has to skip that step. *What an Action can ask Staff for; How Actions become slash and text commands.*
- **Whatever fills a form must be ready within 3 seconds**, because nothing can be sent first to gain time. A slow External system can't fill a list inside a modal. *How choices served by the External system work.*
- **With serenity 0.12.5, a modal can only read text, in up to 5 fields.** Newer fields can be sent, but their answers arrive empty. Using them is a library decision, not only a design one. *What an Action can ask Staff for.*
- **Suggested values are hints.** Staff can submit anything, and a known Discord bug can submit the label instead of the value. The server must check every value again. *How choices served by the External system work.*
- **Slash text options accept line breaks [since September 2026][cl-multiline].** One option can hold several lines, which matters for consoles where a line break ends a command. *How a request is built; How Actions work over RCON and WebSocket.*
- **A custom id holds 100 characters.** That is enough for a reference to stored data, not for the values themselves. *How buttons and menus lead to the next Action.*
- **An ephemeral message can only be edited with an interaction token, for 15 minutes.** Late results need a normal message, or a new click. *How late results come back; What a result shows, and to whom.*
- **`set_commands` deletes every command that isn't in its list, and Rustmail calls it on each READY.** Commands made from Actions must be in that list, or a reconnection removes them. *How Actions become slash and text commands; How a change goes live.*
- **Mentions are recomputed on every edit.** Blocking them when a message is created doesn't protect its later edits. *What a result shows, and to whom.*
- **Guild commands don't exist in DMs.** Users need buttons, or commands registered globally. *Which Actions a User can run, and how.*

## Autocomplete

| Limit | Value |
| - | - |
| Choices per answer | [25][rr-autocomplete] |
| Choice name | [1 to 100 characters][ac-choice] |
| Choice value | [100 characters if text][ac-choice], [±2^53 if a number][ac-type] |
| Option types | [text, integer, number][ac-option] |
| Time to answer | [3 seconds, then the token is invalid][rr-callback] |

- An option can have fixed `choices` or autocomplete, [not both][ac-option]. Fixed choices are [the only valid values][ac-choice]. Suggested ones [are not enforced][ac-option].
- Options already filled in are sent along with the one being typed, but [required ones can still be missing][ac-auto]. A list can depend on an earlier Input only if Staff filled that one first.
- The first request [carries an empty string][i4956], even for a number option. serenity parses this correctly (tested).
- If Staff switch channel after picking a suggestion, Discord can [send its label instead of its value][i7206]. The issue is still open.
- Suggestions are [the only response type listed for autocomplete][rr-types], so an answer can't be deferred. The documentation doesn't say what Staff see when it is late.

serenity 0.12.5 covers all of this: `Interaction::Autocomplete`, `CommandData::autocomplete()` and `CreateAutocompleteResponse`. Rustmail ignores these interactions today.

## Modals

- A modal has [1 to 5 components, a title of 45 characters and a custom id of 100][rr-modal].
- It is an [initial response][rr-types], and an interaction accepts only one: a second attempt gives error [40060, "already been acknowledged"][errors]. So it can't follow a deferred response.
- It can open from a slash command, a context menu, a button or a select menu, but [not from another modal's submission][rr-types]. Two forms in a row need a button between them.
- Submitting it creates a new interaction, with its own token. It can answer with a message, or [edit the message the modal came from][rr-types].

What each Input could use:

| Input | Slash option | Modal, serenity 0.12.5 | Modal, newer fields | On a message |
| - | - | - | - | - |
| Text | [up to 6,000 characters][ac-option] | [up to 4,000][c-text] | same | no |
| Number | [with minimum and maximum][ac-option] | as text | as text | no |
| Yes/no | yes | as text | [Checkbox][c-checkbox] | buttons |
| Fixed list | [25 choices][ac-option] | as text | [Radio Group, 2 to 10][c-radio], or [select, 25][c-select] | select, 25 |
| List from the External system | autocomplete | no | select, filled before opening | select, 25 |
| Member, role, channel | yes | no | [selects][c-user] | selects |
| Attachment | yes | no | [File Upload, up to 10 files][c-file] | no |
| Date, duration | as text | as text | as text | no |

Two details:
- Links to uploaded files [expire][ref-cdn], so an External system that receives one must fetch it soon.
- `file_types` filters [check only the extension][ref-files], not the content.

## Buttons and select menus

| Limit | Classic message | With Components V2 |
| - | - | - |
| Structure | [5 rows][c-legacy] | [40 components in total][cl-limits] |
| Buttons | [5 per row][c-row], so 25 | 5 per row, within the 40 |
| Select menus | [1 per row][c-row], so 5 | 1 per row, within the 40 |
| Text | [2,000 characters][m-edit], plus [6,000 across embeds][m-embed] | [4,000 characters][c-textdisplay] |

- Custom id: [1 to 100 characters, unique in the message][c-id].
- Button label: [80 characters][c-button]. Link button address: [512 characters][c-button].
- Select menu: [25 options, each with a label, a value and a description of 100 characters][c-select]. Longer lists need pages or a search.
- Embeds: [title 256, description 4,096, 25 fields of 256 and 1,024][m-embed]. Going over the total is refused with an error, not cut.

**How long they stay usable.** The documentation gives no expiry for buttons or menus. Each click is a new interaction with a new token, so nothing depends on the token of the original message. Edits to messages older than an hour have [their own limit, error 30046][errors], whose value isn't published. This matters for cards that are refreshed often.

## Commands

| Limit | Value |
| - | - |
| Slash commands per guild | [100][ac-register] |
| User and message context menus per guild | [15 of each][ac-register], [5 before March 2026][cl-menus] |
| Creations per day, per guild | [200][ac-register] |
| Options per command | [25][ac-structure], required ones first |
| Subcommands | [25 per command or group][ac-option], [one level of groups][ac-sub] |
| Total text of one command | [8,000 characters][ac-slash], for names, descriptions and choice values |
| Description | [1 to 100 characters][ac-structure] |

Rustmail registers 26 slash commands, 3 user menus and 1 message menu in the staff guild today. That leaves 74, 12 and 14 for Actions.

- **Slash names**: 1 to 32 characters, letters, digits, `-` and `_`, and [lowercase when the letter has a lowercase form][ac-naming]. Context menu names can use capitals and spaces.
- **Uniqueness** is [per type and per guild][ac-register]. A slash command and a user menu can share a name. Creating a command whose name exists [replaces the old one][ac-create] without an error.
- **Grouping Actions as subcommands** saves slots, with two costs: the base command [can't be run on its own][ac-sub], and all of them share the 8,000 characters.
- **Context menus** [take no arguments][ac-user]. An Action with Inputs must then ask through a modal, or through a message.
- **Visibility**: [people without permission don't see a command][ac-perms]. A bot can only set a default based on Discord permissions. Rules by role or user [need an admin's own OAuth2 token][ac-permissions], so a bot token can't copy an Action's rules there.

serenity 0.12.5 builds all of this, with small gaps: `min_int_value` [takes an unsigned number][s-minint], so negative minimums aren't possible, and `file_types` doesn't exist. Both can be added by sending the definition as JSON.

## One command or all of them

| | `set_commands` | `create_command`, `edit_command`, `delete_command` |
| - | - | - |
| Effect | [Replaces every command of every type][ac-bulk] | Touches one command |
| Needs | The full list, built-in Commands included | The command's id to edit or delete it. Creating works by name |
| Daily limit | [Only new names count][ac-bulkglobal], see "Not verified" | An existing name [answers 200, not 201][ac-create] |
| If Discord refuses one definition | See "Not verified" | The others aren't involved |

Both exist in [serenity 0.12.5][s-guild]. Changes to guild commands are [available immediately][ac-edit].

The options for Actions are to rebuild the full list after each change, or to change one command and also keep it in the list sent on READY. The first has a single code path. The second sends less, but has to store command ids. In dual mode, each guild has its own list and its own limits.

## Interaction tokens

- The first response is due [within 3 seconds, and the token then lasts 15 minutes][rr-callback].
- During that time the bot can [edit or delete the first response, and send, edit or delete followups][rr-followup]. These calls [don't count toward the bot's global rate limit][rate].
- **After 15 minutes**, a normal message can still be edited [through its channel][i3090]. An ephemeral one can't: a member of Discord's team confirms that it is [only editable with the token][i6007].
- A click on an ephemeral message's button gives a new token, which can [update that message][rr-types].
- **Public or ephemeral is decided by the first response**, deferral included, and [can't be changed][rr-create-followup]. If success and failure have different audiences, one of them must be a separate message.
- After a deferral, the first followup [edits the waiting message][rr-create-followup] instead of adding one. Discord calls this behaviour deprecated and recommends editing the original response. Rustmail relies on it today.

## Mentions

Discord applies a [different default to each route][m-allowed]:

| Message | Pings if `allowed_mentions` is missing |
| - | - |
| Normal bot message | users, roles, `@everyone` and `@here` |
| Interaction response and followup | users |
| Edit | [the default for that kind of message, whatever was set at creation][m-allowed] |

- `{"parse": []}` [blocks every mention][m-allowed]. The text still shows them.
- It covers [the message text and Text Display components][m-allowed]. The documentation doesn't mention embeds.
- A bot can only ping `@everyone`, or a role that isn't mentionable, [with the Mention Everyone permission][m-allowed].

serenity can set a default for the whole client, with [`HttpBuilder::default_allowed_mentions`][s-default]. Tested, it is added to:

| Request | Default added |
| - | - |
| Create or edit a message | yes |
| Interaction response | yes |
| Create or edit a followup | yes |
| **Edit the original response** | **no** |
| Raw JSON requests | no |

The exception is visible in [`EditInteractionResponse::execute`][s-editresp]. That call needs its own `allowed_mentions`. A client-wide default would also silence pings that Rustmail wants, such as Alerts and Reminders, unless those set their own.

## Newer than serenity 0.12.5

Version 0.12.5 dates from December 2025. It is the latest release, and [described as the last of the 0.12 series][s-changelog] unless another one is warranted.

| Discord feature | Added | 0.12.5 | `next` branch |
| - | - | - | - |
| [Components V2 for messages][cl-v2] | April 2025 | no | yes |
| [Label, and selects in modals][cl-label] | August and September 2025 | no | yes |
| [File Upload][cl-upload] | October 2025 | no | yes |
| [Radio Group, Checkbox Group, Checkbox][cl-radio] | February 2026 | no | yes |
| [`file_types` filters][cl-filetypes] | August 2026 | no | yes |
| [Collapsible, Overflow Menu, Color Picker][cl-overflow] | December 2026 | no | [open pull request][s-3666] |

Text inputs placed in an action row, the only form 0.12.5 can build, are [deprecated][c-row]. No removal date is given.

### Can raw JSON fill the gap?

**Sending: yes.** The client's methods are public and [accept anything that can be serialized][s-http]. A modal with a Label and a Components V2 message both went out unchanged (tested).

**Receiving: only partly** (tested):

| What arrives | What serenity 0.12.5 gives |
| - | - |
| Modal with text inputs in action rows | the values |
| Modal with any field in a Label | no error, and **no values** |
| Click on a V2 message with text, containers and buttons | the click works, and the message's V2 parts are dropped |
| Click on a message whose action row has an Overflow Menu | **the whole interaction is lost** with a parsing error |

The first loss comes from [`ModalInteractionData`][s-modal], which expects action rows and has no `resolved` field for members or files. serenity parses the gateway message [before any handler sees it][s-ws], raw handlers included, so Rustmail can't read the original JSON.

So Components V2 results are possible today by sending JSON. New modal fields are not, without one of these:

| Option | Gives | Costs |
| - | - | - |
| Stay with text inputs | Works now | Lists, members and files are asked outside the modal. Relies on a deprecated form |
| Patch 0.12.5 to keep the raw modal data | All fields, small change | A fork to maintain |
| Use serenity's `next` branch | Typed support for most of them | Unreleased, [still changing its interaction types][s-3662], needs [Rust 1.100][s-3638] |
| Receive interactions over HTTP | The raw JSON | [Replaces the gateway for all interactions][rr-receiving], and needs a public address |

### Limits of Components V2

- The flag [can't be removed from a message][c-using], and `content` and `embeds` [stop working][cl-v2] with it.
- Its text [doesn't show in push notifications][i8662]. Discord said in October 2026 that it is working on this, without a date.

## Not verified

- **What Staff see when suggestions arrive late**, and how often Discord asks for them while someone types. Check with a test bot that waits 2, 3 and 5 seconds.
- **Whether mentions in embeds ever ping.** The documentation only names the text and components. Check by sending an embed with a user, a role and `@everyone`.
- **Whether buttons ever expire.** No limit is documented. Check by clicking one on a message several months old.
- **The daily limit when replacing guild commands.** "Only new names count" is written for global commands, and not repeated for guild ones. Check by sending the same list more than 200 times in a test guild.
- **Whether one invalid definition makes Discord refuse the whole list** sent by `set_commands`. Check with one invalid name among valid ones.
- **Whether a command's id, and the permissions admins set for it, survive** a replacement or a rename. Check by comparing ids before and after.
- **What Staff see when their Discord client still holds an old version of a guild command.** The version check is only documented for global commands.
- **How long a modal can stay open** before its submission is refused. Check by submitting one after 20 minutes.

[ac-auto]: https://docs.discord.com/developers/interactions/application-commands#autocomplete
[ac-bulk]: https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-guild-application-commands
[ac-bulkglobal]: https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-global-application-commands
[ac-choice]: https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-option-choice-structure
[ac-create]: https://docs.discord.com/developers/interactions/application-commands#create-guild-application-command
[ac-edit]: https://docs.discord.com/developers/interactions/application-commands#edit-guild-application-command
[ac-naming]: https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-naming
[ac-option]: https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-option-structure
[ac-permissions]: https://docs.discord.com/developers/interactions/application-commands#permissions
[ac-perms]: https://docs.discord.com/developers/interactions/application-commands#application-command-permissions-object
[ac-register]: https://docs.discord.com/developers/interactions/application-commands#registering-a-command
[ac-slash]: https://docs.discord.com/developers/interactions/application-commands#slash-commands
[ac-structure]: https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-structure
[ac-sub]: https://docs.discord.com/developers/interactions/application-commands#subcommands-and-subcommand-groups
[ac-type]: https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-option-type
[ac-user]: https://docs.discord.com/developers/interactions/application-commands#user-commands
[c-button]: https://docs.discord.com/developers/components/reference#button-button-structure
[c-checkbox]: https://docs.discord.com/developers/components/reference#checkbox
[c-file]: https://docs.discord.com/developers/components/reference#file-upload
[c-id]: https://docs.discord.com/developers/components/reference#anatomy-of-a-component-custom-id
[c-legacy]: https://docs.discord.com/developers/components/reference#legacy-message-component-behavior
[c-radio]: https://docs.discord.com/developers/components/reference#radio-group
[c-row]: https://docs.discord.com/developers/components/reference#action-row
[c-select]: https://docs.discord.com/developers/components/reference#string-select
[c-text]: https://docs.discord.com/developers/components/reference#text-input
[c-textdisplay]: https://docs.discord.com/developers/components/reference#text-display
[c-user]: https://docs.discord.com/developers/components/reference#user-select
[c-using]: https://docs.discord.com/developers/components/using-message-components
[cl-filetypes]: https://docs.discord.com/developers/change-log#filter-file-types-in-file-uploads-and-attachment-options
[cl-label]: https://docs.discord.com/developers/change-log#introducing-new-modal-components
[cl-limits]: https://docs.discord.com/developers/change-log#raised-component-limits
[cl-menus]: https://docs.discord.com/developers/change-log#updates-to-context-menu-commands
[cl-multiline]: https://docs.discord.com/developers/change-log#slash-command-improvements-and-mobile-fixes
[cl-overflow]: https://docs.discord.com/developers/change-log#overflow-menus-collapsibles-color-pickers-and-thumbnail-sizes
[cl-radio]: https://docs.discord.com/developers/change-log#radio-groups-checkbox-groups-and-checkboxes-in-modals
[cl-upload]: https://docs.discord.com/developers/change-log#introducing-the-file-upload-component-in-modals
[cl-v2]: https://docs.discord.com/developers/change-log#introducing-new-components-for-messages
[errors]: https://docs.discord.com/developers/topics/opcodes-and-status-codes#json
[i3090]: https://github.com/discord/discord-api-docs/issues/3090
[i4956]: https://github.com/discord/discord-api-docs/issues/4956
[i6007]: https://github.com/discord/discord-api-docs/issues/6007
[i7206]: https://github.com/discord/discord-api-docs/issues/7206
[i8662]: https://github.com/discord/discord-api-docs/issues/8662
[m-allowed]: https://docs.discord.com/developers/resources/message#allowed-mentions-object
[m-edit]: https://docs.discord.com/developers/resources/message#edit-message
[m-embed]: https://docs.discord.com/developers/resources/message#embed-object-embed-limits
[rate]: https://docs.discord.com/developers/topics/rate-limits#global-rate-limit
[ref-cdn]: https://docs.discord.com/developers/reference#signed-attachment-cdn-urls
[ref-files]: https://docs.discord.com/developers/reference#file-type-filtering
[rr-autocomplete]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-autocomplete
[rr-callback]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-callback
[rr-create-followup]: https://docs.discord.com/developers/interactions/receiving-and-responding#create-followup-message
[rr-followup]: https://docs.discord.com/developers/interactions/receiving-and-responding#followup-messages
[rr-modal]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-modal
[rr-receiving]: https://docs.discord.com/developers/interactions/receiving-and-responding#receiving-an-interaction
[rr-types]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-interaction-callback-type
[s-3638]: https://github.com/serenity-rs/serenity/pull/3638
[s-3662]: https://github.com/serenity-rs/serenity/pull/3662
[s-3666]: https://github.com/serenity-rs/serenity/pull/3666
[s-changelog]: https://github.com/serenity-rs/serenity/blob/v0.12.5/CHANGELOG.md
[s-default]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/client.rs#L138
[s-editresp]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/builder/edit_interaction_response.rs#L126
[s-guild]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/model/guild/guild_id.rs#L1561
[s-http]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/client.rs#L739
[s-minint]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/builder/create_command.rs#L249
[s-modal]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/model/application/modal_interaction.rs#L222
[s-ws]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/gateway/ws.rs#L119
