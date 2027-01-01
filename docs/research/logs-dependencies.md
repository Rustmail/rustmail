# What serenity, sqlx and the HTTP crates already log

Research for [#610](https://github.com/Rustmail/rustmail/issues/610), part of the [application logs map](https://github.com/Rustmail/rustmail/issues/608). Checked on 2027-01-01, with the versions in Rustmail's `Cargo.lock`.

**[ran]** marks a claim seen by running code: a small program using the same crate versions and features as Rustmail, talking to a fake Discord on a closed network, with fake tokens and fake messages. Everything else was read in the linked source.

Words used here: an **event** is one log entry; a **span** is a period of work with fields, and a formatter usually prints the fields of the open spans next to each event; a **target** is the name filters use, usually the module path.

## Summary

- **serenity writes Users' messages to the log at WARN and DEBUG, and puts them in its INFO spans.** The spans are the larger leak: with the standard formatter at `info`, a normal, valid message was printed next to an unrelated warning. **[ran]**
- **The known case is real but rare, and a second one is more worrying.** serenity warns with the whole payload only when the payload itself is broken. When a known event has one field it can't read, it writes the whole event at DEBUG, and nothing at INFO or above. The bot never receives that message and nothing says so. **[ran]**
- **The bot token is written only by `tungstenite`, at TRACE**, in the raw frames. serenity never printed it. Interaction and webhook tokens do appear in serenity's spans, in one warning and in error values. **[ran]**
- **serenity logs no failed REST call.** A 403, a 404, a 500 or a network error is only returned to the caller. A rate limit is one DEBUG event. If Rustmail doesn't log them, nobody does. **[ran]**
- **A quiet bot writes nothing at DEBUG or above.** An outage writes 1 WARN and 1 INFO every 5 seconds, so about 1,440 lines an hour, with no grouping. An outage where Discord accepts the connection but never answers writes 2 WARN, then nothing. **[ran]**
- **sqlx never prints bound values**, in events or errors. It prints the full SQL text, so a value written inside the SQL is exposed. One error can quote a stored value: a JSON column that can't be decoded. A failed query looks like a successful one in its event. **[ran]**
- **`Debug` of an error is the dangerous form.** For serenity and reqwest it contains the full URL, token included. For `toml` it contains the whole file being read. `Display` is safe for serenity, but not for reqwest or `toml`. **[ran]**
- **Filters can remove most of this, not all.** Standard level filters leave a choice: hide serenity below ERROR and lose its connection events, or keep them with one warning that can quote a value. Removing spans but keeping events needs a few lines of code. **[ran]**

## Events and spans that can carry a secret or message content

"Bytes" means a list of decimal numbers such as `[123, 34, 99]`. It is easy to turn back into text, and a search for the original text doesn't find it.

### At INFO and above

| Crate | Where | Level | What it holds |
|---|---|---|---|
| serenity | [`gateway/ws.rs:146`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#146) | WARN | The whole gateway payload as text, when it can't be parsed. **[ran]** |
| serenity | [`gateway/shard.rs:468`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#468) | WARN | The parse error, which can quote one value of the payload. **[ran]** |
| serenity | [`http/client.rs:5246`](https://docs.rs/serenity/0.12.5/src/serenity/http/client.rs.html#5246) | WARN | The URL of a request answered with an unexpected success code. Contains the interaction or webhook token for those routes. **[ran]** |
| serenity | [`gateway/bridge/shard_queuer.rs:152`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_queuer.rs.html#152), [`gateway/bridge/shard_runner.rs:159`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_runner.rs.html#159) | WARN | The connection error with `Debug`. If the server refused with an HTTP answer, its headers and body (bytes). **[ran]** |
| serenity | [`gateway/shard.rs:414`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#414), [`gateway/shard.rs:279`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#279) | INFO span | The whole gateway event: message text, usernames, interaction token, session id. **[ran]** Also the token of a voice connection (read only). |
| serenity | [`http/client.rs:5213`](https://docs.rs/serenity/0.12.5/src/serenity/http/client.rs.html#5213), [`http/ratelimiting.rs:181`](https://docs.rs/serenity/0.12.5/src/serenity/http/ratelimiting.rs.html#181), [`http/ratelimiting.rs:280`](https://docs.rs/serenity/0.12.5/src/serenity/http/ratelimiting.rs.html#280), [`http/ratelimiting.rs:329`](https://docs.rs/serenity/0.12.5/src/serenity/http/ratelimiting.rs.html#329), [`http/request.rs:67`](https://docs.rs/serenity/0.12.5/src/serenity/http/request.rs.html#67) | INFO span | The request: body and attachments (bytes), file name, interaction or webhook token. The one at line 329 adds the response headers, cookies included. **[ran]** |
| serenity | [`error.rs:174`](https://docs.rs/serenity/0.12.5/src/serenity/error.rs.html#174) | INFO span | The error with `Debug`, so the URL and its token. Opened each time something asks a serenity error for its cause. **[ran]** |
| serenity | [`gateway/ws.rs:323`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#323) | INFO span | The session id. **[ran]** |
| serenity | [`gateway/shard.rs:244`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#244), [`gateway/ws.rs:297`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#297), [`gateway/bridge/shard_runner.rs:286`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_runner.rs.html#286) | INFO span | The bot's activity text. **[ran]** |
| sqlx | [`logger.rs:121`](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/logger.rs.html#121) | WARN | The full SQL of a slow query, without bound values. **[ran]** |

### At DEBUG and TRACE

| Crate | Where | Level | What it holds |
|---|---|---|---|
| serenity | [`client/dispatch.rs:387`](https://docs.rs/serenity/0.12.5/src/serenity/client/dispatch.rs.html#387) | DEBUG | The whole event, when serenity doesn't know it or can't read one of its fields. **[ran]** |
| serenity | [`gateway/ws.rs:133`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#133), [`gateway/ws.rs:140`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#140) | DEBUG | A compressed payload that failed to parse (bytes). **[ran]** |
| sqlx | [`logger.rs:139`](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/logger.rs.html#139) | DEBUG | The full SQL of every query, without bound values. **[ran]** |
| tungstenite | [`protocol/mod.rs:724`](https://docs.rs/tungstenite/0.21.0/src/tungstenite/protocol/mod.rs.html#724), [`protocol/frame/mod.rs:219`](https://docs.rs/tungstenite/0.21.0/src/tungstenite/protocol/frame/mod.rs.html#219) | TRACE | Frames sent: **the bot token**, as bytes and as hexadecimal. **[ran]** |
| tungstenite | [`protocol/mod.rs:413`](https://docs.rs/tungstenite/0.21.0/src/tungstenite/protocol/mod.rs.html#413), [`protocol/frame/mod.rs:200`](https://docs.rs/tungstenite/0.21.0/src/tungstenite/protocol/frame/mod.rs.html#200) | TRACE | Frames received: every message, as text and as hexadecimal. **[ran]** |
| axum | [`macros.rs:12`](https://docs.rs/axum-core/0.5.5/src/axum_core/macros.rs.html#12), target `axum::rejection` | TRACE | The answer sent for a refused request, which quotes the client's value. **[ran]** |
| reqwest | [`connect.rs:2044`](https://docs.rs/reqwest/0.13.5/src/reqwest/connect.rs.html#2044), target `reqwest::connect::verbose` | TRACE | The raw request and answer: `Authorization`, form, tokens. Only if `connection_verbose(true)` is set; it is [off by default](https://docs.rs/reqwest/0.13.5/src/reqwest/async_impl/client.rs.html#301). **[ran]** |

Two places that look risky but were clean:

- `h2` logs its frames at DEBUG and TRACE, but leaves out header values and data on purpose ([`frame/headers.rs:304`](https://docs.rs/h2/0.4.21/src/h2/frame/headers.rs.html#304), [`frame/data.rs:217`](https://docs.rs/h2/0.4.21/src/h2/frame/data.rs.html#217)). No header, query string, form or body was found. **[ran]**
- serenity keeps the bot token in a type whose `Debug` hides it. The token was never found in serenity's events, spans or errors. **[ran]**

## What each crate writes

Two ways of writing exist, and they don't reach a subscriber in the same way.

| Writes with `tracing` | Writes with the older `log` crate | Writes nothing |
|---|---|---|
| serenity, sqlx, axum, hyper-util, h2, tower | tungstenite, tokio-tungstenite, reqwest, rustls 0.22 (gateway), rustls-platform-verifier | hyper, tower-http, rustls 0.23 (REST) |

- Events from the `log` crate arrive only if the bridge from `tracing-log` is installed. The usual `.init()` of `tracing-subscriber` installs it. With `set_global_default` and no bridge, none of them arrived, and everything else did. **[ran]**
- Through the bridge, an event's own metadata says target `log`. The real target has to be asked for with `normalized_metadata()` ([`lib.rs:455`](https://docs.rs/tracing-log/0.2.0/src/tracing_log/lib.rs.html#455)). `EnvFilter` does this. A layer of ours must do it too. **[ran]**
- Bridged events also carry `log.file`, `log.line` and `log.module_path` fields. File paths, there and in normal `tracing` metadata, are paths from the machine that compiled the crate. **[ran]**
- hyper's events are [compiled out](https://docs.rs/hyper/1.13.1/src/hyper/trace.rs.html#5) unless a special compiler flag is set. The related `hyper-util` crate does write events.
- tower-http writes events only with its `trace` feature, which is off here. If it is turned on, its default span [records the full URI](https://docs.rs/tower-http/0.7.1/src/tower_http/trace/make_span.rs.html#89) at DEBUG, query string included, so an OAuth `?code=` would be recorded.
- Rustmail's tree holds reqwest twice: 0.12.28 through serenity, 0.13.5 directly. Their events and errors are the same for our purpose.

### serenity 0.12.5

Targets are module paths starting with `serenity::`. Events are sentences, with the shard number inside the text. They have no separate fields to filter or search on.

| Level | Events |
|---|---|
| ERROR | Invalid token ([`gateway/shard.rs:333`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#333)). Too many guilds for one shard ([`gateway/shard.rs:354`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#354)). Invalid or disallowed intents ([`gateway/shard.rs:364`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#364), [`gateway/shard.rs:369`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#369)). Each is followed by "Shard handler received err" ([`gateway/bridge/shard_runner.rs:426`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_runner.rs.html#426)). |
| WARN | Connection attempt failed ([`gateway/bridge/shard_queuer.rs:152`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_queuer.rs.html#152)). Connection closed, with Discord's code and reason ([`gateway/shard.rs:374`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#374)). Gateway rate limit reached ([`gateway/shard.rs:346`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#346)). Heartbeat failed ([`gateway/bridge/shard_runner.rs:113`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_runner.rs.html#113)). Sequence number off ([`gateway/shard.rs:282`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#282)). Shutdown of a shard timed out ([`gateway/bridge/shard_manager.rs:284`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_manager.rs.html#284)). Unreadable payload (table above). |
| INFO | Shard started ([`gateway/bridge/shard_runner.rs:103`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_runner.rs.html#103)), restarted ([`gateway/bridge/shard_manager.rs:236`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_manager.rs.html#236)), session resumed ([`gateway/shard.rs:297`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#297)), connection lost ([`gateway/shard.rs:462`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#462)), connection attempt put back in the queue ([`gateway/bridge/shard_queuer.rs:153`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/bridge/shard_queuer.rs.html#153)). |
| DEBUG | Ready received ([`gateway/shard.rs:287`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#287)), hello, identify, REST rate limits ([`http/ratelimiting.rs:364`](https://docs.rs/serenity/0.12.5/src/serenity/http/ratelimiting.rs.html#364)), unknown or unreadable event. |
| TRACE | Heartbeats, and one event per loop of the shard runner. |

All its spans are at INFO. They come from `#[instrument]`, which records every argument with `Debug` unless told to skip it.

### sqlx 0.9.1

| Target | Level | When | Fields |
|---|---|---|---|
| `sqlx::query` ([`logger.rs:139`](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/logger.rs.html#139)) | DEBUG | Every query | `summary` (first four words), `db.statement` (full SQL, empty when the query has four words or fewer), `rows_affected`, `rows_returned`, `elapsed`, `elapsed_secs` |
| `sqlx::query` ([`logger.rs:121`](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/logger.rs.html#121)) | WARN | A query over 1 second | The same, plus `slow_threshold` and the message "slow statement: execution time exceeded alert threshold" |
| `sqlx::pool::acquire` ([`pool/inner.rs:319`](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/pool/inner.rs.html#319)) | WARN | More than 2 seconds to get a connection | `acquired_after_secs`, `slow_acquire_threshold_secs` |
| `sqlx_core::pool` and `sqlx_sqlite` | DEBUG to ERROR | Connection checks, a rollback that fails | Mostly the error |

The levels and the 1 second limit are [defaults](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/connection.rs.html#204), changed with `log_statements` and `log_slow_statements`. The 2 seconds are a [default of the pool](https://docs.rs/sqlx-core/0.9.1/src/sqlx_core/pool/options.rs.html#154).

sqlx runs SQLite on its own thread, but carries the caller's span over ([`connection/worker.rs:32`](https://docs.rs/sqlx-sqlite/0.9.1/src/sqlx_sqlite/connection/worker.rs.html#32)). A query event therefore shows which operation made the query. **[ran]**

### axum, reqwest, hyper-util, h2, tungstenite, rustls

| Crate | ERROR, WARN, INFO | DEBUG | TRACE |
|---|---|---|---|
| axum | "accept error", when it can't accept connections ([`serve/listener.rs:156`](https://docs.rs/axum/0.8.9/src/axum/serve/listener.rs.html#156)) | none | Connections accepted, refused requests |
| reqwest | none | "starting new connection", host only ([`connect.rs:929`](https://docs.rs/reqwest/0.13.5/src/reqwest/connect.rs.html#929)) | Retries, raw traffic if verbose |
| hyper-util | Rare warnings on socket options | IP address and port, connection reuse, connection errors. No path, header or body | Pool details |
| h2 | none | Frames, without values | The same, and many spans |
| tungstenite | none | Handshake done, close frame received | Every frame, in clear |
| tokio-tungstenite | none | Errors while sending or closing | File and line only, very frequent |
| rustls 0.22 | TLS alerts (WARN) | Handshake choices | Handshake messages |
| rustls-platform-verifier | Certificate refused (ERROR, [`verification/others.rs:150`](https://docs.rs/rustls-platform-verifier/0.6.2/src/rustls_platform_verifier/verification/others.rs.html#150)), system certificate not loaded (WARN) | Number of system certificates | none |

Two smaller sources: `axum-extra` has ERROR events only for its `Attachment` and `InternalServerError` types, and `tower` has TRACE events about its internal queues, never seen in our runs.

axum logs no request and no answer, whatever the status. It also logs nothing when a handler panics; only the standard panic message appears. **[ran]**

## Which ones can hold something private

The tables above list them. Four points need more detail.

### The spans leak through events that look harmless

serenity opens a span holding the whole gateway event, then logs inside it. The warning "Sequence off" ([`gateway/shard.rs:282`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#282)) contains two numbers. With the standard formatter at `info`, the line also printed the full message being handled, because the formatter adds the fields of the open spans. **[ran]**

A layer of ours that stores span fields would store them for every event, with or without a warning.

Rustmail's own events are not affected: serenity runs each handler in a new task with no parent span. **[ran]**

### The known warning is narrower than we thought

The warning at [`gateway/ws.rs:146`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/ws.rs.html#146) needs a broken payload: invalid JSON, an unknown opcode, or a sequence number of the wrong type. It also needs a text frame. For a compressed frame the warning has no payload, and the bytes go to DEBUG instead. Discord says that [not all payloads are compressed][gateway] even when compression is on, so both paths exist. **[ran]**

If one field of a known event has an unexpected type, none of this happens. serenity's `Event` type has a catch-all `Unknown` variant ([`model/event.rs:1425`](https://docs.rs/serenity/0.12.5/src/serenity/model/event.rs.html#1425)), which takes the event. Three things follow, all **[ran]**:

- the event handler for messages is not called, so the bot never sees the message;
- the only trace is the DEBUG event at [`client/dispatch.rs:387`](https://docs.rs/serenity/0.12.5/src/serenity/client/dispatch.rs.html#387), with the full content;
- a [`RawEventHandler`](https://docs.rs/serenity/0.12.5/src/serenity/client/event_handler.rs.html#507) does receive it, and can log the event's `kind` (for example `MESSAGE_CREATE`) without its content.

### Tokens in URLs

- **Interaction token**: [valid for 15 minutes][interactions].
- **Webhook token**: Discord calls it a "secure token". With it, a webhook can be read, changed or deleted [without any other authentication][webhook].

Both are part of the URL path, so hiding query strings is not enough.

### The rate limit callback

serenity calls `EventHandler::ratelimit` with the delay, limit, method and path. It is the readable alternative to its DEBUG event, which names the route by an internal number. For webhook and interaction routes, the path contains the token. **[ran]**

## How much they write

Measured with one shard. Lines are counted at the given level and above, dependencies only.

| Situation | INFO and above | DEBUG | TRACE |
|---|---|---|---|
| Quiet bot, per hour | 0 | 0, plus 1 per SQL query | About 118,000 |
| One message received | 0 | 0 | About 20 events and 5 spans |
| One REST call | 0 | 2 | About 4, and 5 spans |
| Discord asks to reconnect | 1 INFO | A few | |
| Connection cut | 3 INFO | A few | |
| Connection closed with a code | 1 WARN, 1 INFO | A few | |
| Session refused, new session needed | 1 WARN, about 7 INFO, over 5 seconds | A few | |
| Discord down, connection refused or error 502 | 1 WARN and 1 INFO every 5 seconds | 1 every 5 seconds | |
| Discord accepts the connection but never answers | 2 WARN and 4 INFO, then nothing | A few, then nothing | |
| REST rate limit | 0 | 1 per 429 answer | |
| Slow SQL query | 1 WARN | | |

All rows are **[ran]**. Details that matter:

- **Outage.** About 720 WARN and 720 INFO an hour, each a repeat of the same two sentences. serenity then reconnects alone. There is no "connected again" event at INFO after a new session: "Received Ready" is at DEBUG. After a resumed session there is one, "Resumed".
- **Silent outage.** When the server accepts the connection but never answers, we saw no time limit. In a test of 70 seconds, the last event came 12 seconds after the start, and nothing followed until the server came back. Those 12 seconds come from a test heartbeat of 5 seconds. serenity only notices at the second heartbeat without an answer, so with a real interval of about 41 seconds it takes longer.
- **Detecting an outage from code.** serenity calls no handler when a connection is lost. `shard_stage_update` was called only when the bot was connected again. Asking `ShardManager::runners` works: the shard left the list about 5 seconds after a cut connection, and about 13 seconds after the start of a silent outage, with the same 5 second heartbeat.
- **Spans cost time even when nothing is printed.** Each REST body is turned into text 5 times. Sending a 10 MB attachment took 1.1 seconds and a peak of 179 MB of memory with serenity's spans on, against 0.05 to 0.07 seconds and 31 MB with the spans off. Nothing was written to the log in either case. Optimised build, three runs each.
- **Slow query that failed.** A write blocked for 1.5 seconds by a lock, and then refused, is logged as "slow statement". Nothing in the event says it failed.
- **axum out of file handles.** One ERROR, then a pause of one second before the next attempt, so at most one line per second.

## Which ones an owner needs to see

This section lists what each event tells an owner, and what is missing. Choosing is for a later ticket.

**Useful as they are**

| Event | What the owner learns |
|---|---|
| "Sent invalid authentication, please check the token." (ERROR) | The token is wrong. `Client::start` also returns an error. **[ran]** |
| "Disallowed gateway intents have been provided." (ERROR) | A setting is missing in the Discord portal. `Client::start` also returns an error. **[ran]** |
| Too many guilds, invalid intents (ERROR) | The bot can't start |
| Connection closed, with a reason (WARN) | Why Discord cut the connection |
| "accept error" from axum (ERROR) | The panel can't accept connections |
| `sqlx::query` slow, `sqlx::pool::acquire` slow (WARN) | The database is slow or blocked |
| Certificate refused (ERROR) | A proxy or the system certificates are wrong |

**Useful once, noise when repeated**: "Err starting shard" (WARN), "Websocket error" and "Resumed" (INFO). Discord says disconnects are [semi-regular and should be expected][gateway].

**Noise**: "Re-queueing start of shard", "Failed to cleanly shutdown shard", "Sequence off", "Telling shard queuer to start shard".

**Never logged by any dependency, so ours to write**

- A REST call that failed, whatever the reason. **[ran]**
- A message that serenity could not read (DEBUG only, with its content). **[ran]**
- A REST rate limit at a visible level. **[ran]**
- "Connected again" after an outage with a new session. **[ran]**
- A SQL query that failed, or a pool that gave up (`PoolTimedOut`). **[ran]**
- A panel or API request, its status, or a panic in its handler. **[ran]**

## What their error types print

| Error type | `Display` | `Debug` |
|---|---|---|
| `serenity::Error` | Safe in every case tested: "Invalid Form Body (content: Must be 2000 or fewer in length.)", "Error while sending HTTP request." No URL. **[ran]** | **Full URL, with the interaction or webhook token. [ran]** An `Error::Decode` also holds a JSON value ([`error.rs:34`](https://docs.rs/serenity/0.12.5/src/serenity/error.rs.html#34)). |
| `reqwest::Error` | **Full URL**, path and query included. A user and password in the URL are removed. Body not included. **[ran]** | Same |
| `sqlx::Error` | SQLite's message: names of tables, columns and constraints, sometimes a piece of the SQL. No full SQL, no bound value. A JSON column that can't be decoded **quotes the stored value**. **[ran]** | Same information |
| `toml::de::Error` | **The whole line of the file** where the error is, and the wrong value. **[ran]** | **The whole file. [ran]** |
| `serde_json::Error` | Quotes the value when it has the wrong type. Not for a syntax error. **[ran]** | Same |
| axum rejections | Text sent to the client; quotes the client's value for a body or path. **[ran]** | Same information |
| `reqwest::Response`, `reqwest::Request` | none | URL and headers. A bearer token is hidden; a custom header such as `x-api-key` and response cookies are not. No body. **[ran]** |

Points that are easy to miss:

- **Logging an error as a `tracing` error field prints its causes.** The standard formatter follows the chain of causes ([`fmt/format/mod.rs:1276`](https://docs.rs/tracing-subscriber/0.3.24/src/tracing_subscriber/fmt/format/mod.rs.html#1276)). A serenity error logged as `error = &err as &dyn Error` printed the webhook token through the reqwest error inside it, although serenity's own `Display` is safe. **[ran]**
- **reqwest offers `without_url()`** to remove the URL, and its documentation [warns about secrets in URLs](https://docs.rs/reqwest/0.13.5/src/reqwest/error.rs.html#17). It must be called on the error itself. Inside a serenity error, the reqwest error is only reachable as a field or a cause. **[ran]**
- **The `toml` line can hold a secret**: a token written without quotes, or with a missing quote, is on the line that is printed. When a required field is missing at the top level, the line printed is the first one of the file. `message()` leaves the line out, but still quotes a value of the wrong type. `span()` gives the position, from which the line number can be computed. **[ran]**
- **Discord's own error text is in serenity's `Display`**: a code and a sentence about the rule that was broken. This is what an owner can search for.

## What filters can hide, and what needs code

### What each filter left in the log

The same scenario each time: valid and broken messages, replies, interactions, a failing webhook, attachments. "Ours" is an event written by the test program with a serenity error in an error field. All **[ran]**.

| Filter | Spans from dependencies | User's message | Tokens |
|---|---|---|---|
| `debug` | Printed | Printed, many times | Interaction and webhook |
| `info` (also the default of `fmt().init()`) | Printed | Printed 8 times, one of them a valid message | Webhook, through "ours" |
| `warn` | Not printed | Printed 5 times | Webhook, through "ours" |
| `info,serenity=warn` | Not printed | Printed 5 times | Webhook, through "ours" |
| `info,serenity=warn,serenity::gateway::ws=error` | Not printed | One value, quoted by the parse error at [`gateway/shard.rs:468`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#468) | Webhook, through "ours" |
| `info,serenity=error` | Not printed | None | Webhook, through "ours" |
| `info,serenity::gateway::ws=error` and spans removed by code | Removed | One value, same place | Webhook, through "ours" |

### Filters are enough for

- **The bot token and raw frames**: `tungstenite=off`. It doesn't cover `tokio_tungstenite`, which is harmless but very frequent. Not installing the `log` bridge, or the compile-time feature `log/max_level_warn`, also removes them, whatever the filter says at run time. Both also remove reqwest's DEBUG events. Without the bridge, the "certificate refused" ERROR is lost too. **[ran]**
- **The full payload in the warning**: `serenity::gateway::ws=error`. The warning at [`gateway/shard.rs:468`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#468) still says that a payload could not be read.
- **All SQL text**: `sqlx::query=off`, or `log_statements` and `log_slow_statements` on the connection. Hiding it also hides slow queries.
- **The cost of serenity's spans**: any filter that stops `serenity` at WARN or above. The bodies are then not turned into text. **[ran]**

A filter that a person can change at run time can also be changed to something that leaks. `trace` or `serenity=debug` in a configuration file brings everything back. A rule that must hold at any level has to be in code, before or after that filter.

### Code is needed for

- **Keeping serenity's INFO events without its spans.** `EnvFilter` and `Targets` decide on target and level, and treat spans and events alike. A [`filter_fn`](https://docs.rs/tracing-subscriber/0.3.24/src/tracing_subscriber/filter/filter_fn.rs.html#104) can refuse spans whose target is not ours. It took three lines and worked. **[ran]**
- **The two remaining WARN events that can hold a value** ([`gateway/shard.rs:468`](https://docs.rs/serenity/0.12.5/src/serenity/gateway/shard.rs.html#468), [`http/client.rs:5246`](https://docs.rs/serenity/0.12.5/src/serenity/http/client.rs.html#5246)): drop them by target and level, or write our own event in their place. Cutting `serenity::gateway::shard` at ERROR also hides the reason of a closed connection and "Resumed".
- **Everything in "never logged by any dependency"** above.
- **Grouping the repeats of an outage**, and noticing an outage that writes nothing.
- **Cleaning errors before they become fields**: no `Debug` of serenity, reqwest or `toml` errors, and no automatic chain of causes.
- **Hiding build paths** if file names are stored.

### Two ways to treat dependencies

| | List what is refused | List what is accepted |
|---|---|---|
| Idea | Let dependencies through, block the known leaks | Block dependencies, let chosen events through or rewrite them |
| After an update of a dependency | A new leak passes until someone notices | A new useful event is missed until someone notices |
| Detail for a hard problem | Available by changing a level | Needs an accepted list per area |
| Fit with "no message content at any level" | Depends on this list being complete | Holds by construction for dependencies |

## Not verified

- **Real Discord traffic.** Everything ran against a fake server. Real volumes, and how often Discord sends a payload that serenity can't read, are unknown.
- **A token revoked while the bot is connected.** The test used a wrong token at start. Whether Discord closes an open connection, and with which code, was not checked.
- **The gateway over TLS.** The fake gateway had no encryption, so events of `rustls` 0.22 were only read in the source.
- **The time limit of a silent outage.** The test lasted 70 seconds. No limit was seen in that time.
- **Windows and macOS.** The list of crates is the same, but nothing ran there.
- **Other serenity features** (voice, several shards, the standard framework) were not exercised.
- **Discord's error sentences.** Some may quote the value that was refused. Only the sentence about a message that is too long was tested.
- **Errors of `hyper` and `h2` printed alone.** They were only seen inside reqwest errors.

[gateway]: https://docs.discord.com/developers/events/gateway
[interactions]: https://docs.discord.com/developers/interactions/receiving-and-responding
[webhook]: https://docs.discord.com/developers/resources/webhook
