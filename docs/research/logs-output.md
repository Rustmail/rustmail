# What log output must respect where Rustmail runs

Research for [#611](https://github.com/Rustmail/rustmail/issues/611), part of the [application logs map](https://github.com/Rustmail/rustmail/issues/608). It gives facts and trade-offs. The decisions belong to other tickets.

**How to read the claims.** "Checked" means a small test program was run on Linux, with Rust 1.99, `tracing-subscriber` 0.3.24 and systemd 263. Everything else was read in the linked source and not run. **Windows was not tested**, and neither was macOS. No Docker container was started: Docker's line-cutting code was copied from its source into a small test program and run there. The same was done with the code that reads the console in Pterodactyl.

## Summary

1. **"Is it a terminal?" is necessary but not sufficient for colours.** The default `tracing-subscriber` output never asks: it sends colour codes into pipes and files, unless `NO_COLOR` is set or the program turns them off (checked).
2. **A line stays whole everywhere only up to 16,383 bytes.** Docker cuts longer lines into parts, and a cut JSON line is no longer valid JSON. The journal cuts at 48 KiB, Pterodactyl at 64 KiB.
3. **One line is one entry.** Docker, the journal and hosting panels all split an event written on several lines. In the journal, only the first line of a multi-line error keeps its level (checked).
4. **Only the journal shows a time by default.** Docker stores a time but hides it by default. Pterodactyl and a plain terminal add none. The journal always shows one, so a line there can show two times, and one may be local while the other is UTC (checked).
5. **Under systemd, a `<3>` at the start of a line sets its level.** It must be the very first characters, before any colour code (checked).
6. **Values can forge log lines.** `tracing-subscriber` escapes colour codes inside values but not line breaks. Text with a line break followed by `<0>`, written to stdout, created a separate "emergency" entry in the journal (both checked). JSON output doesn't have this problem.
7. **Writing logs can stop or crash the program.** `println!` and `eprintln!` panic when the write fails, and block when nobody reads (checked). This touches the principle "a failure in logging never blocks or crashes the bot".
8. **There is no agreement on stdout or stderr.** Of 11 comparable servers, 5 use stdout, 5 use stderr and 1 uses both. The choice mostly shows in Docker.

## Environments

| Environment | Terminal? | Colours | Who adds the time | Long lines | Several lines | Encoding |
|---|---|---|---|---|---|---|
| Linux or macOS terminal | Yes | Yes, unless `TERM=dumb` | Nobody | Wrapped on screen | Shown as written | UTF-8 in practice |
| Pipe or file | No | Codes stay in the text | Nobody | Kept | Shown as written | Bytes kept |
| Docker, no `-t` | No, and `TERM` isn't set | Codes are stored, then shown by `docker logs` | Docker, shown only with `docker logs -t` | Cut every 16 KiB | One entry per line | UTF-8. A character on a cut is destroyed |
| Docker with `-t` or `tty: true` | Yes, `TERM=xterm` | Yes | Same | Same | Same | Same |
| systemd service | No, and `TERM` isn't set | Removed in the default view, and a nuisance in exports | The journal, always shown | Cut every 48 KiB | One entry per line | UTF-8. Other control characters hide the text |
| Windows Terminal | Yes | Yes | Nobody | Wrapped on screen | Shown as written | Handled by Rust |
| Old Windows console | Yes | Only after the program turns them on | Nobody | Wrapped on screen | Shown as written | Handled by Rust, but the font may lack symbols |
| Windows, redirected to a file | No | Codes stay in the text | Nobody | Kept | Shown as written | Depends on the shell, see below |
| Pterodactyl and Pelican | Yes, `TERM=xterm` | Yes, reset at the end of each line | Nobody | Cut at 64 KiB | One event per line | UTF-8 |

The sections below give the source for each cell.

## 1. Detecting a terminal, and colours

**Detection.** Rust has [`IsTerminal`](https://doc.rust-lang.org/std/io/trait.IsTerminal.html) in its standard library. It answers for one stream at a time. Checked:

| Situation | stdout | stderr |
|---|---|---|
| Pipe or file | no | no |
| Pseudo-terminal | yes | yes |
| Pseudo-terminal with `TERM=dumb` | **yes** | **yes** |
| Pseudo-terminal, stdout piped to another program | no | yes |
| systemd service | no | no |

So `TERM` needs its own check, and the question must be asked about the stream the logs really go to.

**The conventions**

| Variable | Rule | Source |
|---|---|---|
| `NO_COLOR` | Set and not empty: no colour by default. A configuration file or a command-line option may override it. It covers colour only, not bold or underline | [no-color.org](https://no-color.org) |
| `FORCE_COLOR` | Set and not empty: colour even in a pipe | [force-color.org](https://force-color.org) |
| `CLICOLOR_FORCE`, `CLICOLOR` | Same idea, older. The page now says it is **deprecated** in favour of the two above, and asks existing software to treat `FORCE_COLOR` as another name for `CLICOLOR_FORCE` | [bixense.com/clicolors](https://bixense.com/clicolors/) |
| `TERM=dumb` | Not part of these conventions. Rust's `anstyle-query` treats `dumb`, or no `TERM` at all outside Windows, as "no colour" | [`anstyle-query`](https://github.com/rust-cli/anstyle/blob/68b5cf0eb9981517fd55a0f1313486b1e13144bd/crates/anstyle-query/src/lib.rs) |

**The conventions disagree when `NO_COLOR` and `FORCE_COLOR` are both set.** The example on force-color.org lets `FORCE_COLOR` win. The clicolors page lets `NO_COLOR` win.

**What the Rust crates do**

- `tracing-subscriber` turns colours on unless `NO_COLOR` is set ([`fmt_layer.rs` L743](https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/fmt_layer.rs#L743)). Checked: a pipe, `TERM=dumb` and `CLICOLOR=0` all still gave colour codes. The program must decide and call `with_ansi(...)`.
- `anstream` shows one complete order: an explicit choice, then `NO_COLOR`, then `CLICOLOR_FORCE`, then `CLICOLOR=0`, then "is it a terminal and is `TERM` usable" ([`auto.rs` L198](https://github.com/rust-cli/anstyle/blob/68b5cf0eb9981517fd55a0f1313486b1e13144bd/crates/anstream/src/auto.rs#L198)). It doesn't read `FORCE_COLOR`.

## 2. Docker

**Time.** Docker records a UTC time when it receives each line ([`copier.go` L121](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/logger/copier.go#L121)). `docker logs` shows it only with [`--timestamps`](https://docs.docker.com/reference/cli/docker/container/logs/). If the program writes no time, a user who runs the documented `docker logs rustmail` sees none.

Local time inside the container follows `TZ`, which Rustmail's Docker guide already sets. The `debian:trixie-slim` base image includes the [time zone data](https://github.com/docker-library/repo-info/blob/master/repos/debian/local/trixie-slim.md) this needs.

**stdout and stderr**

- Without `-t`, Docker stores which stream each line came from ([json-file format](https://docs.docker.com/engine/logging/drivers/json-file/)).
- `docker logs` sends stored stderr lines to its own stderr ([`logs.go` L77](https://github.com/docker/cli/blob/v29.10.2/cli/command/container/logs.go#L77)). So `docker logs rustmail | grep ERROR` doesn't filter lines written to stderr. The user needs `2>&1`.
- With `-t`, both streams become one ([API description](https://github.com/moby/moby/blob/docker-v29.10.2/api/swagger.yaml#L9147)).
- With Docker's `journald` driver, **every stderr line is stored as an error and every stdout line as information** ([`journald.go` L171](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/logger/journald/journald.go#L171)). The `<3>` prefix isn't read there.

**Long lines.** Docker reads into a 16 KiB buffer and cuts when it fills up ([`copier.go` L22 and L136](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/logger/copier.go#L22)). Checked with the copied code:

- 16,383 bytes plus the line break stays whole. 16,384 bytes is cut.
- 40,000 bytes became three stored records with the same time. Only the last one ends with a line break.
- A two-byte character on the cut became two `�` in the `json-file` format.

`docker logs` prints the parts one after the other, so the line looks whole. With `--timestamps`, each part gets its own time, in the middle of the text ([`logstream.go` L88](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/server/httputils/logstream/logstream.go#L88)). Tools that read the logs must join the parts. Vector does so by default ([`auto_partial_merge`](https://github.com/vectordotdev/vector/blob/v0.64.0/src/sources/docker_logs/mod.rs#L190)). Fluent Bit needs [an option](https://docs.fluentbit.io/manual/pipeline/inputs/tail).

**Without `-t`.** There is no terminal, and `TERM` isn't set. Docker sets `TERM=xterm` only with a terminal ([`container.go` L825](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/container/container.go#L825)). Rustmail's documented commands don't use `-t`, so automatic detection gives no colour. An owner who wants colour needs `tty: true`, `FORCE_COLOR` or a Rustmail setting. Colour codes are stored as they are, and take space in the log file.

**Rotation** ([Docker's guide](https://docs.docker.com/engine/logging/configure/))

| Driver | Default limit |
|---|---|
| `json-file`, the default | **None.** The file grows until the disk is full |
| `local`, which Docker recommends | 5 files of 20 MB, compressed |

Rustmail can't change this from inside the container. It depends on the `max-size` setting, which Rustmail's guide shows as optional. This matters for reference scenario 5.

**Blocking.** By default, Docker delivers logs in blocking mode: if the driver is slow, the program's write waits. Docker warns that applications "are likely to fail in unexpected ways when STDERR or STDOUT streams block". The `non-blocking` mode drops messages instead ([same guide](https://docs.docker.com/engine/logging/configure/#configure-the-delivery-mode-of-log-messages-from-container-to-log-driver)).

## 3. systemd

The unit in Rustmail's "First Steps" page sets no output option. So stdout goes to the journal, and stderr goes to the same place ([`StandardOutput=`, `StandardError=`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html#StandardOutput=)). Checked: entries from both streams looked identical, with nothing to tell them apart.

**Time.** The journal records when it received the line, and `journalctl` always shows it. Checked with the default `tracing-subscriber` output: each line showed the journal's local time, then the program's UTC time.

**Level.** There are two ways to give it.

| Way | How | Gains | Costs |
|---|---|---|---|
| Prefix | Start the line with `<3>` error, `<4>` warning, `<6>` information or `<7>` debug ([sd-daemon](https://www.freedesktop.org/software/systemd/man/latest/sd-daemon.html)) | Very simple. `journalctl -p err` and journal colours work | One level per line. Looks odd anywhere else |
| Native protocol | Send the entry to the journal's socket, for example with [`tracing-journald`](https://docs.rs/tracing-journald) | Fields become searchable, and several lines stay one entry | Linux only. A separate output, not the text on stdout |

Checked for the prefix:

- It is removed from the displayed text. Without it, every line has the level "information", including stderr.
- It is ignored after a space or a colour code.
- It applies to one line only. For a three-line error, `journalctl -p err` showed the first line alone.
- After a cut at 48 KiB, the following parts go back to "information".

`tracing-journald` maps INFO to "notice" and DEBUG to "information" by default ([`lib.rs` L64](https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-journald/src/lib.rs#L64)), which can be changed.

**Knowing that the output goes to the journal.** systemd sets [`JOURNAL_STREAM`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html#%24JOURNAL_STREAM) to the device and inode numbers of the stream. Its manual says that testing only whether the variable exists isn't enough, because child programs inherit it. Checked: a program whose output was a pipe still had the variable set. Comparing the numbers with the real stream gave the right answer each time.

**Colours.** `journalctl` removes colour codes in its default view and colours lines by level instead (checked). The raw codes come back with `-o cat` or `--all`. An entry with colour codes is exported in JSON as a list of byte numbers, not as text (checked, and [documented](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html#-o)). Another control character, such as a bell, made the default view show `[13B blob data]` instead of the message.

**Long lines.** The limit is [`LineMax=`](https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html#LineMax=), 48 KiB by default. Checked: a 100,000-byte line became three entries. The JSON export also replaces any field over 4,096 bytes with `null` unless `--all` is given (checked).

**Too many lines.** By default the journal drops what a service writes beyond 10,000 messages in 30 seconds, a number it raises when there is free disk space ([`RateLimitBurst=`](https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html#RateLimitIntervalSec=)). It records how many it dropped. This matters for reference scenario 4.

## 4. Windows

Nothing in this section was run.

**Colours**

- Colour codes work in the console only when `ENABLE_VIRTUAL_TERMINAL_PROCESSING` is set on the output ([Microsoft](https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#output-sequences)).
- It is on by default when the console runs for another terminal, as in Windows Terminal. In the old console window it is off unless a registry value turns it on ([console source](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/host/screenInfo.cpp#L30)).
- So `IsTerminal` says "yes" in an old console that would print `←[31m` as text. The program must turn the mode on, and use no colour if that fails. Gitea does exactly this ([`color_console_windows.go`](https://github.com/go-gitea/gitea/blob/v29.0.0/modules/log/color_console_windows.go#L13)), and so does `anstream`. No code for it was found in `tracing-subscriber`.
- Windows Terminal is the default on [Windows 11 since 22H2](https://devblogs.microsoft.com/commandline/windows-terminal-is-now-the-default-in-windows-11/). Older systems open the old console.

**Unicode**

- In a console, Rust converts UTF-8 to UTF-16 and calls `WriteConsoleW` ([`windows.rs` L236](https://github.com/rust-lang/rust/blob/1.101.0/library/std/src/sys/stdio/windows.rs#L236)). The code page therefore doesn't matter, and the program doesn't need to change it.
- The old console couldn't show a symbol missing from its font, emoji included ([Microsoft, 2018](https://devblogs.microsoft.com/commandline/windows-command-line-unicode-and-utf-8-output-text-buffer/)). Plain letters for levels (`ERROR`, `WARN`) are safe everywhere. Symbols such as `✓` are not.

**Redirected to a file.** Rust writes the UTF-8 bytes unchanged ([`windows.rs` L124](https://github.com/rust-lang/rust/blob/1.101.0/library/std/src/sys/stdio/windows.rs#L124)). What reaches the file depends on the shell:

| Shell | Result of `>` |
|---|---|
| PowerShell 7.4 and later | Bytes kept for stdout. Not when stderr is merged into it with `2>&1` ([about_Redirection](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection?view=powershell-7.5#redirecting-output-from-native-commands)) |
| Windows PowerShell 5.1 | Treated as text and saved as UTF-16 ([about_Character_Encoding](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1)). A JSON file made this way isn't UTF-8 |

**Blocking.** In the old console, selecting text with the mouse makes writes wait until the selection ends ([`_stream.cpp` L710](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/host/_stream.cpp#L710)). A bot that logs directly from its tasks would pause with it.

## 5. Hosting panels: Pterodactyl and Pelican

Both run the program in Docker with a terminal ([`container.go` L248](https://github.com/pterodactyl/wings/blob/v1.13.6/environment/docker/container.go#L248)). So detection says "terminal", `TERM` is `xterm`, and stdout and stderr are merged. Pelican started from the same code, and its [history reading](https://github.com/pelican-dev/wings/blob/v1.0.0/environment/docker/container.go#L553) and default log storage are the same.

| Topic | What happens | Source |
|---|---|---|
| Time | None is added, live or in the history | [`container.go` L396](https://github.com/pterodactyl/wings/blob/v1.13.6/environment/docker/container.go#L396) |
| Display | Each line goes to a terminal emulator in the page (xterm.js), which understands colours | [`Console.tsx` L77](https://github.com/pterodactyl/panel/blob/v1.15.3/resources/scripts/components/server/console/Console.tsx#L77) |
| Colour across lines | The page resets colours after every line. Checked on the reading side: only the first line of a two-line red message carries the code | Same |
| Dark grey | "Bright black", often used for secondary text, is white at 20% opacity on black, so nearly invisible | [`Console.tsx` L34](https://github.com/pterodactyl/panel/blob/v1.15.3/resources/scripts/components/server/console/Console.tsx#L34) |
| Long lines | Live: cut at 65,536 bytes, and the rest becomes another line (checked with the copied code) | [`utils.go` L23](https://github.com/pterodactyl/wings/blob/v1.13.6/system/utils.go#L23) |
| History | Opening the page shows the last 150 lines | [`config.go` L258](https://github.com/pterodactyl/wings/blob/v1.13.6/config/config.go#L258) |
| History of a stopped server | **Nothing is sent** when the program isn't running | [`websocket.go` L474](https://github.com/pterodactyl/wings/blob/v1.13.6/router/websocket/websocket.go#L474), same in Pelican |
| History and long lines | The history is read with Go's default scanner. A line over 64 KiB ends the reading, and later lines are missing (checked on the scanner) | [`container.go` L408](https://github.com/pterodactyl/wings/blob/v1.13.6/environment/docker/container.go#L408) |
| Storage | One file of 5 MB, in non-blocking mode | [`config_docker.go` L118](https://github.com/pterodactyl/wings/blob/v1.13.6/config/config_docker.go#L118) |
| Too many lines | More than 2,000 lines in 100 ms: the extra lines aren't shown | [`config.go` L327](https://github.com/pterodactyl/wings/blob/v1.13.6/config/config.go#L327) |

**The text of one line can become an interface.** The panel marks a server as "running" when a console line contains a text chosen in its configuration file, called an egg ([`listeners.go` L161](https://github.com/pterodactyl/wings/blob/v1.13.6/server/listeners.go#L161)). If an egg for Rustmail waits for "Rustmail is online", changing that sentence leaves the server "starting" forever. Colour codes in the middle of the text also break the match, unless the egg asks to remove them.

If Rustmail exits because of a wrong token, an owner who opens the page afterwards gets no history at all. They see the error only if the page was open when it was printed. This matters for reference scenario 1.

## 6. Messages on several lines

| Where | What the reader gets |
|---|---|
| Terminal, file | The lines as written. `grep` finds only the matching line |
| Docker | One record per line, each with its own time (checked with the copied code) |
| Journal through stdout | One entry per line. Only the first has the level from the prefix (checked) |
| Journal through its native protocol | One entry with all its lines, displayed aligned (checked) |
| Pterodactyl, Pelican | One event per line, colour lost after the first (checked with the copied code) |
| JSON | Always one line: the line break is written `\n` (checked) |

**Line breaks inside values.** In the text output of `tracing-subscriber`, a string value is quoted and its line breaks become `\n`. A value recorded as `Display` (`%value`) keeps its real line breaks (both checked). Its clean-up covers colour and other control codes, not line breaks ([`escape.rs`](https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/format/escape.rs)). Text that comes from Discord or from an error message can therefore start a new line that looks like a real event.

Possible ways to handle it: replace line breaks with a visible mark, indent the following lines so they can't be taken for events, or repeat the time and level on each one.

## 7. What tools that read JSON lines expect

Each line must be one complete JSON object, which brings back the 16,383-byte limit.

| Tool | Time | Level | Message |
|---|---|---|---|
| `tracing-subscriber` `.json()` | `timestamp` | `level`, upper case | `fields.message`, or `message` with `flatten_event(true)` |
| [Elastic ECS](https://www.elastic.co/guide/en/ecs/current/ecs-base.html) | `@timestamp` | [`log.level`](https://www.elastic.co/guide/en/ecs/current/ecs-log.html) | `message` |
| [Datadog](https://docs.datadoghq.com/logs/log_configuration/pipelines/) | `@timestamp`, `timestamp`, `date`, ... | `status`, `severity`, `level`, ... | `message`, `msg`, `log` |
| [Google Cloud](https://docs.cloud.google.com/logging/docs/structured-logging) | `time`, `timestamp` | `severity` | `message` |
| [Grafana Loki](https://github.com/grafana/loki/blob/v3.7.11/pkg/validation/limits.go#L70) | Set by the collector | `level`, `severity`, `log.level`, `lvl`, ... in the first two levels of the object. Text only | Shows the whole line |
| [lnav](https://github.com/tstack/lnav/blob/v0.14.1/src/formats/rust_tracing_log.json), format for Rust's `tracing` | `timestamp` | `level` | **`fields/message`** |
| [hl](https://github.com/pamburus/hl/blob/v0.36.8/etc/defaults/config.toml#L61) | `ts`, `time`, `timestamp`, `@timestamp` | `level` | `msg`, `message` |
| [pino](https://github.com/pinojs/pino/blob/main/docs/api.md), bunyan (Node.js) | `time` | `level`, a number | `msg` |

- **Names.** `timestamp`, `level` and `message` at the top of the object are understood by the most tools in this table. Google Cloud wants `severity` instead of `level`.
- **Flat or nested.** `flatten_event(true)` puts `message` where most tools look for it. lnav's ready-made format reads `fields/message`, the default nested form, so it would not find a flat message.
- **Time format.** `2027-01-01T14:11:35.208785Z` (UTC, ISO 8601) is what `tracing-subscriber` writes (checked). ECS shows the same style, and Datadog accepts it. Datadog refuses entries older than 18 hours.
- **Level values.** `trace`, `debug`, `info`, `warn` and `error` are the common set. Loki ignores upper or lower case. [OpenTelemetry](https://github.com/open-telemetry/opentelemetry-specification/blob/main/specification/logs/data-model.md#field-severitynumber) gives the same levels numbers: 1, 5, 9, 13 and 17.

Traps, all checked:

- **Name clashes.** With `flatten_event(true)`, a field called `level` or `timestamp` gives the same key twice in the object, and `jq` kept the second value. Even without it, a span field called `name` clashes with the span's own name.
- **Discord IDs.** An ID written as a JSON number is changed by JavaScript: `175928847299117063` became `175928847299117060`. Discord itself [sends IDs as strings](https://discord.com/developers/docs/reference#snowflakes) for this reason. The panel reads events in a browser, so this matters there too.
- **Errors.** An error recorded with `?` gives Rust's `Debug` text. Recorded as an error value, it gives the readable message.

## 8. What comparable servers send to stdout and stderr

| Server | Logs go to | Colours | Source |
|---|---|---|---|
| Vaultwarden (Rust) | stdout | None | [`main.rs` L338](https://github.com/dani-garcia/vaultwarden/blob/1.38.0/src/main.rs#L338) |
| Lemmy (Rust, `tracing`) | stdout | Always off. JSON is a setting | [`lib.rs` L395](https://github.com/LemmyNet/lemmy/blob/0.19.22/src/lib.rs#L395) |
| Tuwunel (Rust, `tracing`) | stdout, or stderr under systemd | A setting, on by default | [`console.rs` L72](https://github.com/matrix-construct/tuwunel/blob/v2.1.1/src/core/log/console.rs#L72) |
| Gitea (Go) | stdout, stderr is a setting | If it is a terminal | [`log.go` L141](https://github.com/go-gitea/gitea/blob/v29.0.0/modules/setting/log.go#L141) |
| Modmail (Python, Discord) | stdout | Inside messages | [`models.py` L228](https://github.com/modmail-dev/Modmail/blob/v4.2.1/core/models.py#L228) |
| Meilisearch (Rust, `tracing`) | stderr | The `tracing` default | [`main.rs` L37](https://github.com/meilisearch/meilisearch/blob/v1.60.2/crates/meilisearch/src/main.rs#L37) |
| Matrix Authentication Service (Rust, `tracing`) | stderr, through a separate writing thread | If it is a terminal | [`main.rs` L65](https://github.com/element-hq/matrix-authentication-service/blob/v1.31.1/crates/cli/src/main.rs#L65) |
| Stalwart (Rust) | stderr, ignoring write errors | A setting | [`stdout.rs` L33](https://github.com/stalwartlabs/stalwart/blob/v1.4.0/crates/common/src/telemetry/tracers/stdout.rs#L33) |
| Caddy (Go) | stderr | Readable text in a terminal, JSON otherwise | [`logging.go` L45](https://github.com/caddyserver/caddy/blob/v2.11.9/logging.go#L45) |
| Navidrome (Go) | stderr | Left to its library | [`configuration.go` L475](https://github.com/navidrome/navidrome/blob/v0.66.0/conf/configuration.go#L475) |
| modmailbot (Node.js, Discord) | Both: information on stdout, errors on stderr | None | [`index.js`](https://github.com/Dragory/modmailbot/blob/v3.11.0/src/index.js) |

**For stdout:** the [twelve-factor](https://12factor.net/logs) guidance, and `docker logs | grep` works without `2>&1`.

**For stderr:** stdout stays free for real results such as `--help` and `--version`. systemd calls it "[usually the preferred destination for log data](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html#%24JOURNAL_STREAM)". Rust's own documentation reserves [`println!`](https://doc.rust-lang.org/std/macro.println.html) for the main output of a program.

**For both:** the level is partly visible in Docker. But the order between the two streams isn't guaranteed, because Docker reads each one separately ([`copier.go` L46](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/logger/copier.go#L46)).

Two servers adapt to systemd. Navidrome adds the `<3>` prefixes, and only when its owner turns that on, because `JOURNAL_STREAM` can be present outside a service. Tuwunel can send entries through the native protocol, and turns colours off when it does.

## 9. When the output can't be written

The ticket doesn't ask this, but the checks touched a fixed principle of the map.

| Situation | `println!` | `writeln!` with the error ignored | `tracing_subscriber::fmt()` defaults |
|---|---|---|---|
| The reader of stdout is gone | **Panics**, exit code 101 | Continues | Continues, and writes a warning on stderr for every event |
| The readers of stdout and stderr are both gone | **Panics** | Continues | **Panics**, exit code 101 |
| stdout is a file on a full disk (simulated with `/dev/full`) | **Panics** | Continues | Continues, and writes a warning on stderr for every event |
| Both are files on a full disk (simulated) | Not run | Not run | **Panics**, exit code 101 |
| The reader has stopped reading | **Waits**, after about 64 KB | Not run | Not run |

Everything except "Not run" was checked. `println!` [documents the panic](https://doc.rust-lang.org/std/macro.println.html). The 64 KB is the size of a [Linux pipe](https://man7.org/linux/man-pages/man7/pipe.7.html). In `tracing-subscriber`, the panic comes from an `eprintln!` used to report its own failures ([`fmt_layer.rs` L1053](https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/fmt_layer.rs#L1053)). It is on by default in `fmt()` and off by default in `fmt::layer()`. It can be changed with `log_internal_errors`.

## Not verified

- **Windows**: nothing was run. That covers colours in the old console, symbols, redirection, the effect of selecting text, and the exact text Windows PowerShell 5.1 saves for accented letters.
- **macOS**: nothing was run. It should behave like Linux for terminals and pipes.
- **Docker**: no container was started. The cutting of lines was checked on code copied from its source, not on a running Docker. The effects of `-t`, `--timestamps`, rotation and blocking mode come from the source and documentation.
- **Pterodactyl and Pelican**: no panel was run. The page itself (colours, dark grey, emoji width) was read in the source only. Hosts can change every limit listed.
- **Eggs**: a code search on GitHub found no Rustmail egg. Private ones may exist, and the console text they wait for isn't known.
- **JSON tools**: Loki, Datadog, Google Cloud, Elastic, lnav and hl weren't run. Only `jq` and Node.js were.
- **A stopped or very slow journal**: whether it makes the program wait wasn't tested.
- **Versions**: behaviour was read in the versions linked above. Older Docker, systemd or Rust versions may differ.
