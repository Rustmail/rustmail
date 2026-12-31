# What RCON and WebSocket servers expect and answer

Checked on 2026-12-31.

Source links point to the commit that was read. "Minecraft jar" means the official [26.4.1 server][mc-jar], whose class names are readable; its classes were decompiled. "Tested" means a small program run for this ticket. For Minecraft, that program talked to the jar's own RCON class with a fake command handler behind it, not to a full server.

## What this means for the design

- **Source RCON never says whether a command worked.** The reply is text with no status, so an unknown command looks like any other answer. An Action needs its own rule to tell success from failure, or must show "sent, here is the reply". *How a response is read; How Actions work over RCON and WebSocket.*
- **No method finds the end of a reply on every server.** Each known method breaks on at least one game, so this is a setting of the Connection or a documented limit. *What a Connection holds.*
- **Quoting a value isn't enough to stop a second command.** On Valve and FiveM consoles a line break splits commands even inside quotes, and a quote escaped with a backslash still closes them. *How Actions work over RCON and WebSocket.*
- **A value can do harm without a second command.** In Minecraft `@a` in place of a player name targets everyone, and a space adds an argument. Only a strict pattern on the Input prevents that. *What an Action can ask Staff for.*
- **JSON escaping doesn't protect Rust's web console.** The JSON holds a console line, which is parsed again after decoding. *How a request is built.*
- **No reply doesn't mean the command didn't run.** Minecraft can finish it after Rustmail stopped waiting. Sending it again can give an item twice. *What happens when a Run goes wrong.*
- **Two RCON clients on one Minecraft server can get each other's reply.** The server keeps a single reply buffer. Rustmail can only avoid this for its own Runs. *Which limits and confirmations apply to a Run.*
- **A wrong password must not be retried in a loop.** Several servers block the address after a few failures, which matters for health checks. *What a Connection holds.*
- **Several "RCON" servers don't speak Source RCON.** FiveM, BattlEye and Hell Let Loose each have their own protocol, and Palworld is dropping RCON. The editor should say "Source RCON". *How the Connection and Action editors look and behave.*
- **A console password can be part of the address.** Rust puts it in the WebSocket path, so the address itself is a Secret there. *How Secrets are stored, replaced and kept hidden.*

## Source RCON

**Packets.** A packet is a size, an id and a type, each a 32-bit little-endian integer, then text and two zero bytes ([client source][gorcon-packet]). Type 3 logs in and type 2 runs a command. The server answers a login with type 2 and a command with type 0. A refused login has the id -1.

**Login differs by server.**

| Server | Good password | Wrong password |
| - | - | - |
| Valve's description, as followed by [a Go client][gorcon-auth] | An empty type 0 packet, then type 2 | Type 2 with id -1 |
| Minecraft (tested) | Type 2 only | Type 2 with id -1, connection stays open |
| Squad ([SquadJS][squad-auth]) | [An extra packet][squad-login], then type 2 | Closes the connection after about 250 ms, with no reply |

**Limits.**

- Minecraft reads at most 1,460 bytes at once, and closes the connection without a word if that isn't exactly one packet. A command of 1,446 bytes works and one of 1,447 doesn't. Two packets sent together, or one sent in two parts, also close it (tested).
- Minecraft splits replies every 4,096 *characters*, not bytes. A reply of accented letters came in packets of 8,192 bytes (tested). [Squad does the same][squad-size]. A client that refuses packets over 4,096 bytes fails here.
- Valve's console code has a [512-byte buffer][valve-max] and skips a command of 511 bytes or more, with [a warning on the server][valve-skip].

**Finding the end of a reply.**

| Method | Used by | Breaks when |
| - | - | - |
| Read one packet only | [gorcon][gorcon-exec] | The reply is longer than one packet |
| Send an empty command behind, stop at its reply | `rcon`, `rercon`, [SquadJS][squad-marker] | Factorio [doesn't answer an empty packet][rcon-lib]. Minecraft closes if both packets arrive together, unless the client waits for the first reply. The server also runs one more command |
| Stop after a silence | `rcon-tokio` (150 ms) | The server is slow: the reply looks empty (tested with a 400 ms command) |
| Stop at a packet that isn't full | Described on [the wiki][mc-rcon] | The reply is an exact multiple of 4,096 characters: nothing follows (tested) |

On Minecraft, a packet of an unknown type such as 200 also works as a marker. It gets `Unknown request c8` and runs nothing (tested).

**Encoding.** The [Minecraft wiki][mc-rcon] says ASCII, but the 26.4.1 jar reads and writes UTF-8. A zero byte ends the command. Palworld's documentation warns that [multi-byte characters in user names can be dropped][pal-rcon]. `rcon` and `rercon` return an error on text that isn't UTF-8, and lose the reply.

**Failed and unknown commands.**

- Minecraft puts syntax errors in the same reply as successes, starting for example with `Unknown or incomplete command`. Several messages are joined with no line break between them (jar, `RconConsoleSource`).
- FiveM prints [`No such command …`][fivem-unknown] as plain text.
- A command that prints nothing gives an empty reply on Minecraft (tested). That can be a success.
- In Factorio, a script must call [`rcon.print`][factorio-rcon] to answer the caller.

**Security.** Nothing is encrypted, password included ([wiki][mc-rcon]). Minecraft runs RCON commands with owner rights, and listens on all addresses unless `server-ip` is set (jar).

## Who offers it today

| Server | Protocol | State |
| - | - | - |
| Minecraft Java | Source RCON over TCP, port 25575, off by default | Present in 26.4.1. The newer management protocol doesn't replace it, see below |
| Counter-Strike 2 | Source RCON | `rcon_password` and the `sv_rcon_*` settings are in the [November 2026 build][cs2] |
| V Rising | Source RCON | Official guide, ["currently with limited functionality"][vrising] |
| Factorio | RCON over a [port or address option][factorio-cli] | Current |
| Project Zomboid, Conan Exiles, ARK: Survival Evolved | Source RCON | [Tested by gorcon][gorcon-readme]; no publisher document read |
| Squad | Source RCON with its own quirks: [malformed packets][squad-broken] and [chat messages nobody asked for][squad-chat] | Current in SquadJS |
| Rust | WebSocket with `rcon.web 1`, [the suggested setting][rust-wiki]. Source RCON with `rcon.web 0`, where clients need [two workarounds][gorcon-rust] | Current |
| Palworld | Source RCON | [Deprecated, "scheduled to stop functioning in an upcoming update"][pal-rcon]. Its [REST API][pal-rest] with Basic authentication fits an HTTP Connection |

**Same name, other protocol:**

- **FiveM**: [UDP][fivem-docs]. One datagram holds [the password, a space and the command][fivem-rcon]. The answer is one datagram starting with `print`, and nothing guarantees it arrives.
- **BattlEye**: [UDP][berc], with checksums and numbered messages. The client must confirm each server message, and send something every 45 seconds.
- **Hell Let Loose**: TCP, with [its own header, a key exchange and JSON bodies][hll]. Unlike Source RCON, it returns status codes such as 200, 400 and 401.

## WebSocket consoles and JSON-RPC

| | Rust web console | Minecraft management protocol |
| - | - | - |
| Login | [Password as the path][webrcon]: `ws://host:port/password` | `Authorization: Bearer <secret>` (jar) |
| Wrong login | A bare close frame [instead of an HTTP answer][gorcon-ws-auth] | HTTP 401 with a JSON body (jar) |
| Request | [`{"Identifier": 1002, "Message": "status", "Name": "WebRcon"}`][webrcon] | JSON-RPC 2.0: `id`, `method`, `params` |
| Reply | [`Message`, `Identifier`, `Type`, `Stacktrace`][gorcon-ws-msg] | `result`, or `error` with a code |
| Matching | Same `Identifier` | Same `id` |
| Unrequested messages | Console output and chat | Notifications: players joining, saves, status |
| Encryption | Facepunch's own web client [isn't served over HTTPS][rust-wiki] and uses `ws://` | On by default, with a [keystore the owner provides][mc-msmp] |

**Rust.** The message format is now confirmed in Facepunch's own client. It uses [identifiers above 1000][webrcon] for its requests and treats everything else as console output. Some commands, such as `playerlist`, return [JSON inside the `Message` text][webrcon-players], so picking a value out means decoding twice.

**Minecraft management protocol.**

- It has [no method to run a command or give an item][mc-msmp]; the jar's method list confirms it. It manages players, bans, operators, settings and game rules, so it can't replace RCON for `/give` or `/tp`.
- The `Origin` check only applies when the secret is sent in `Sec-WebSocket-Protocol`. A client that sends the Bearer header needs no `Origin` (jar).
- With encryption on, the owner supplies the certificate, so a self-signed one is likely. The Connection then needs a way to trust it.
- Errors use the standard codes -32700 and -32600 to -32603 (jar).

**Matching rules in JSON-RPC.** A reply must carry the request's `id`. If the server couldn't read the request, [the `id` is null][jsonrpc]. With one request at a time, an error with a null `id` is therefore the answer. The server also numbers its own messages, so a reply is a message with `result` or `error`, not just a matching number.

**Messages nobody asked for.** A client has to skip them until the matching reply. Three limits follow:

- Time must be counted for the whole exchange. The Go client [restarts its timer at each message][gorcon-ws-read], so a busy console can hold it forever.
- The number or total size of skipped messages needs a ceiling.
- Skipped messages can hold chat and player names. Showing or recording them would leak data unrelated to the Run.

**What "one request, one reply" excludes.** Servers that log in with a first message need two exchanges. Pterodactyl's console expects [an `auth` event][wings] before a command.

## Characters that add a second command

| Console | Splits commands on | Do quotes protect? |
| - | - | - |
| Valve ([public SDK][valve-split]) | `;` and line feed | From `;` only. A line feed [splits even inside quotes][valve-legacy]. A `"` in the value closes them |
| FiveM ([source][fivem-split]) | `;`, line feed, carriage return | From `;` only. The splitter ignores backslashes but [the argument parser accepts `\"`][fivem-escape], so `say "a\";quit"` becomes two commands |
| Minecraft (jar) | Nothing: one packet is one command | Not needed, but a space separates arguments, and [`@a` or `@e`][mc-select] picks many targets |
| Factorio | No separator documented | A line without `/` is [a chat message][factorio-console]. `/c` runs Lua, so a value placed inside code can become code |
| Rust | Not documented | [A community thread][rust-thread] says one command per line in the game console, but not for the server console |
| ARK | [`\|` in the in-game console][ark] | Whether RCON splits on it is unverified |

The Valve and FiveM rows were tested with their splitting code copied into a small program. Valve's engine isn't public, so the SDK shows its console rules but not that RCON goes through the same function.

**Options for a value typed by Staff**, or taken from a Discord name:

| Option | Gain | Cost |
| - | - | - |
| Refuse control characters, `;`, `"`, `\` and `\|` everywhere | One rule, covers every console above | Refuses some legitimate reasons and names, on Minecraft too |
| Remove them silently | No error to explain | The command isn't what Staff typed |
| A list of refused characters per Connection | Fits each game | The admin must know the console; a wrong choice opens a hole |
| A pattern per Input, such as digits only | The only one that also stops `@a` and extra arguments | More work for the admin |

Control characters have no valid use in any of these consoles, including the zero byte that cuts a Minecraft command short. Free text, such as a ban reason, is the hard case: it needs spaces and often quotes.

## Connections, limits and restarts

| | One connection per request | One shared connection |
| - | - | - |
| Gain | Nothing to repair. Never reads another request's late reply | No login each time |
| Cost | A new login each time. Minecraft logs two lines per connection (jar) | Needs a queue, reconnection and a way to drop late replies |
| Server side | A burst of Runs opens many connections | Unrequested messages must be read all the time, or they pile up |

- **Order.** Minecraft must receive one packet at a time, so requests on a shared connection must wait for each other. SquadJS closes the connection when [a reply comes out of order][squad-order].
- **Shared buffer.** In the Minecraft jar, every RCON client writes to one reply buffer with no lock. Two commands at the same moment can mix or lose their replies, even on separate connections.
- **Number of connections.** The Minecraft classes set no maximum and never close an idle RCON client. The management protocol gives 10 seconds to finish the WebSocket handshake.
- **Failed logins.** Counter-Strike 2 bans a user after [5 failures in 30 seconds, or 10 in all][cs2], by its default settings. Rust has [automatic bans for failed logins][rust-bans]. FiveM [limits attempts per address][fivem-rcon] and stops answering.
- **Restart.** The connection drops, and a new one is refused until the server listens again. Minecraft opens RCON late in its startup. Its management protocol opens [before the game server][mc-msmp] and answers most requests with error -32600 until it is ready.
- **Stopping commands.** A command that stops the server may never get its reply.

## Rust crates

| | `rcon` 0.6.0 | `rercon` 1.2.0 | `rcon-tokio` 0.1.4 |
| - | - | - | - |
| Released | [2021-12][crate-rcon] | [2021-08][crate-rercon] | [2026-02][crate-tokio] |
| Downloads in 90 days | 7,412 | 22 | 64 |
| Bring your own connection, needed to check the address first | Yes | No | No: it accepts one, but gives no way to set its password |
| Full Minecraft packet of 4,096 characters | Works | Not tested | Fails: refuses sizes over 4,096 (tested) |
| Limit on what the server sends | None. A negative size panics (tested) | None | Per packet, not in total |
| Time limit | None, the caller adds it | Connection only | Yes, but a slow reply becomes an empty success (tested) |
| Other | Has Minecraft and Factorio modes | Login expects one packet, so it fails if an empty one comes first | Can reconnect and send the command again. Its settings print the password in debug output (tested) |

**Writing the client** means one packet format, a login and one of the end-of-reply methods. It gives size limits, a total time limit and control over the connection. The cost is owning the quirks of each server. **Using `rcon`** saves the packet code, but needs a wrapper for time, size and the panic, and its last release is five years old.

**`tokio-tungstenite`.** Version 0.21 (December 2023) comes with serenity 0.12.5; the latest is 0.30.

- [`client_async_tls_with_config`][tt-tls] takes a connection that is already open, so an address check can come first. The same function accepts custom certificates.
- It doesn't follow redirects.
- Default limits are [64 MiB per message and 16 MiB per frame][tt-config], and can be lowered. There is no time limit.
- It answers pings only while the caller is reading.
- As built for serenity, it trusts public certificate authorities only, not those installed on the machine.
- At trace level it logs [the whole handshake][tt-trace], including Rust's password path and any `Authorization` header.
- Depending on 0.21 adds no second copy, but ties the version to serenity's. A newer one adds a copy.

## Not verified

- **Valve's protocol page** refuses automated reading. The Source RCON facts come from clients and the Minecraft jar. To check: open it in a browser.
- **Counter-Strike 2**: how it logs in, splits long replies and treats `;` over RCON. To check: a local server.
- **Rust's server** is closed source. Still open: whether `;` or a line break splits a command, how many wrong passwords block an address and for how long, and whether encryption can be turned on. To check on a live server: send `status;status` and `status\nstatus`.
- **ARK and other Unreal games**: whether `|` splits commands sent by RCON. To check: send two harmless commands.
- **Factorio**: line breaks in a command, and the empty packet, which comes from the `rcon` crate's documentation only.
- **Project Zomboid, Conan Exiles, V Rising**: separators, encoding and end of reply.
- **Which games use BattlEye's protocol** today. Bohemia's wiki refuses automated reading.
- **Mixed replies on Minecraft** were read in the code, not reproduced. Modified servers such as Paper were not read.

[mc-jar]: https://piston-data.mojang.com/v1/objects/20079a472e74225dc17f924ae69eb7710b372f58/server.jar
[mc-rcon]: https://minecraft.wiki/w/RCON
[mc-msmp]: https://minecraft.wiki/w/Minecraft_Server_Management_Protocol
[mc-select]: https://minecraft.wiki/w/Target_selectors
[gorcon-readme]: https://github.com/gorcon/rcon/blob/ee38ab9793a296a003d36002ee279df1c1cf06b6/README.md
[gorcon-packet]: https://github.com/gorcon/rcon/blob/ee38ab9793a296a003d36002ee279df1c1cf06b6/packet.go
[gorcon-auth]: https://github.com/gorcon/rcon/blob/ee38ab9793a296a003d36002ee279df1c1cf06b6/rcon.go#L212
[gorcon-exec]: https://github.com/gorcon/rcon/blob/ee38ab9793a296a003d36002ee279df1c1cf06b6/rcon.go
[gorcon-rust]: https://github.com/gorcon/rcon/blob/ee38ab9793a296a003d36002ee279df1c1cf06b6/rcon.go#L276
[gorcon-ws-auth]: https://github.com/gorcon/websocket/blob/485ecc1d745de07d3c638fd7c8b5fe299a846a28/websocket.go#L57
[gorcon-ws-msg]: https://github.com/gorcon/websocket/blob/485ecc1d745de07d3c638fd7c8b5fe299a846a28/message.go
[gorcon-ws-read]: https://github.com/gorcon/websocket/blob/485ecc1d745de07d3c638fd7c8b5fe299a846a28/websocket.go#L138
[squad-auth]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L447
[squad-size]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L16
[squad-broken]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L180
[squad-chat]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L11
[squad-order]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L91
[squad-marker]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L514
[squad-login]: https://github.com/Team-Silver-Sphere/SquadJS/blob/7a0f16d351e0e6127afd1b32eb1498124e4f68dc/core/rcon.js#L439
[valve-split]: https://github.com/ValveSoftware/source-sdk-2013/blob/93cc9fd08e7fcf31c91429bedf205f4d369eadea/src/tier1/commandbuffer.cpp#L163
[valve-legacy]: https://github.com/ValveSoftware/source-sdk-2013/blob/93cc9fd08e7fcf31c91429bedf205f4d369eadea/src/tier1/commandbuffer.cpp#L196
[valve-max]: https://github.com/ValveSoftware/source-sdk-2013/blob/93cc9fd08e7fcf31c91429bedf205f4d369eadea/src/public/tier1/convar.h#L207
[valve-skip]: https://github.com/ValveSoftware/source-sdk-2013/blob/93cc9fd08e7fcf31c91429bedf205f4d369eadea/src/tier1/convar.cpp#L407
[cs2]: https://github.com/SteamDatabase/GameTracking-CS2/blob/1f0929becf45ae98da160cdc3e62e84745fdeebc/DumpSource2/convars.txt
[vrising]: https://github.com/StunlockStudios/vrising-dedicated-server-instructions/blob/master/1.1.x-pc/INSTRUCTIONS.md
[factorio-cli]: https://wiki.factorio.com/Command_line_parameters
[factorio-console]: https://wiki.factorio.com/Console
[factorio-rcon]: https://lua-api.factorio.com/latest/classes/LuaRCON.html
[pal-rcon]: https://docs.palworldgame.com/api/rcon
[pal-rest]: https://docs.palworldgame.com/api/rest-api/palwold-rest-api
[rust-wiki]: https://wiki.facepunch.com/rust/Creating-a-server
[rust-bans]: https://commits.facepunch.com/506037
[rust-thread]: https://oxidemod.com/forum/rust-support/1250298102286012416
[webrcon]: https://github.com/Facepunch/webrcon/blob/3d8b4e0fea61628895d40534c602c504ff186a98/js/rconService.js
[webrcon-players]: https://github.com/Facepunch/webrcon/blob/3d8b4e0fea61628895d40534c602c504ff186a98/js/rconService.js#L120
[ark]: https://ark.wiki.gg/wiki/Console_commands
[fivem-docs]: https://docs.fivem.net/docs/server-manual/server-commands/
[fivem-rcon]: https://github.com/citizenfx/fivem/blob/7ed0acb05ce13a581b6b244ccddee724dfe4a9ea/code/components/citizen-server-impl/include/outofbandhandlers/RconOutOfBand.h#L23
[fivem-unknown]: https://github.com/citizenfx/fivem/blob/7ed0acb05ce13a581b6b244ccddee724dfe4a9ea/code/client/citicore/console/Console.Commands.cpp#L101
[fivem-split]: https://github.com/citizenfx/fivem/blob/7ed0acb05ce13a581b6b244ccddee724dfe4a9ea/code/client/citicore/console/Console.cpp#L199
[fivem-escape]: https://github.com/citizenfx/fivem/blob/7ed0acb05ce13a581b6b244ccddee724dfe4a9ea/code/client/citicore/console/Console.cpp#L534
[berc]: https://www.battleye.com/downloads/BERConProtocol.txt
[hll]: https://github.com/MarechJ/hll_rcon_tool/blob/6ede7593ef259946dfb7e1bf3de99acc3f10272c/rcon/connection.py
[jsonrpc]: https://www.jsonrpc.org/specification#response_object
[wings]: https://github.com/pterodactyl/wings/blob/develop/router/websocket/message.go
[rcon-lib]: https://docs.rs/rcon/0.6.0/rcon/struct.Builder.html#method.enable_factorio_quirks
[crate-rcon]: https://crates.io/crates/rcon
[crate-rercon]: https://crates.io/crates/rercon
[crate-tokio]: https://crates.io/crates/rcon-tokio
[tt-tls]: https://docs.rs/tokio-tungstenite/0.21.0/tokio_tungstenite/fn.client_async_tls_with_config.html
[tt-config]: https://docs.rs/tungstenite/0.21.0/tungstenite/protocol/struct.WebSocketConfig.html
[tt-trace]: https://docs.rs/tungstenite/0.21.0/src/tungstenite/handshake/client.rs.html
