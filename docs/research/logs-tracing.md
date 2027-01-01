# What the `tracing` crates give us, and what we would have to write

Research for [#609](https://github.com/Rustmail/rustmail/issues/609), part of the [application logs map](https://github.com/Rustmail/rustmail/issues/608). Checked on 2027-01-01.

**[ran]** marks a claim checked with a small program. Everything else comes from the linked source. Tests used `tracing` 0.1.45, `tracing-core` 0.1.37, `tracing-subscriber` 0.3.24, `tracing-appender` 0.2.6, `tracing-log` 0.2.0, serenity 0.12.5 and sqlx 0.9.1, with rustc 1.99 on a 16-core x86-64 Linux desktop that was also busy with other builds.

Words used here: a **span** is a period of work with fields (for example one Command), an **event** is one log entry, a **subscriber** receives both, and a **layer** is one part of a subscriber, usually one output.

## Summary

- **`tracing` can feed the terminal, storage and the panel from one event.** Fields arrive typed, with those of the surrounding spans. No strong reason was found to build on something else.
- **The storage and panel outputs are ours to write**, as layers. So are the counting of lost events, the protection against panics, the grouping of repeated errors and the level that goes back by itself.
- **The usual "one filter per output" setup has open bugs.** It can lose a warning, send a debug event to the wrong output, and hide the operation's fields from an output set to WARN. One global filter plus one layer of ours that routes events to the outputs avoided all of them in our tests.
- **Changing levels live works**, for all outputs or for one.
- **By default, logging can block or crash the bot.** Writing to a terminal nobody reads blocks the async workers. A panic in a layer reaches the code that logged. A panic hook that logs can then abort the process.
- **`tracing-appender` never blocks the caller, but it does not count events lost to a disk error**, only those lost to a full queue. Its files rotate by time, never by size.
- **Context does not follow `tokio::spawn`, channels or `spawn_blocking` by itself.** serenity starts each event handler in a new task with no span, so the handler is where an operation begins.
- **serenity's own spans contain the body of each Discord request**, message text included, as a list of byte numbers. Spans from dependencies must not be stored as they come.
- **In tests, a capture per test misses spawned tasks on a multi-thread runtime and is sometimes flaky.** One global capture, sorted by a span per test, was reliable.

## One event, several outputs

A `Registry` holds the spans, and any number of layers are stacked on it. Each layer receives every event, and each can have its own filter and format ([layer docs][layer-docs]). **[ran]**

There are two ways to give each output its own levels.

| | Filter per output (`with_filter`) | One global filter and a routing layer of ours |
|---|---|---|
| What we write | Nothing | A layer that checks each output's levels, and the union of those levels for the global filter |
| Ready-made `fmt` layer | Works directly | Its text formatting has to be called or replaced |
| Operation's fields in an output at WARN | Lost, unless the filter lets spans through | Kept, if the global filter keeps our spans |
| Event logged while building another event | Wrong outputs (see below) | Correct |
| `enabled!` and `log_enabled!` | Can make the next event disappear | No effect |
| Limit | [64 filters][filter-limit] | None |

Both columns were tested, the second one with public APIs only (`reload`, `Targets`, a `Layer`). **[ran]**

**Problem 1: a filter also hides spans.** With an output at WARN and the operation's span at INFO, the output receives the warning without the Ticket number. The same happens with `LevelFilter` and with `EnvFilter`. A filter that always accepts our spans fixes it. **[ran]**

**Problem 2: nested events.** The decision of each filter is kept in one variable per thread ([source][filter-state]). If building an event logs something else, that variable is overwritten. In our test, `debug!("outer {}", f())`, where `f` logs a warning, went wrong twice: the INFO output received the debug event and lost the warning. Open since 2023: [#2448], [#2704]. **[ran]**

**Problem 3: asking whether a level is enabled.** `tracing::enabled!` and `log::log_enabled!` set the same variable and leave it set. With one output at INFO and one at DEBUG, calling `enabled!` before each event made the INFO output lose 3 events out of 3. Open: [#2519]. sqlx does this for each query ([source][sqlx-logger], [sqlx #3751]). With SQLite it happens on sqlx's own thread, and none of our 200 events sent after queries were lost. **[ran]** The contributor with the most commits in 2026 says this is ["basically impossible to fix with the current API"][2519-hds], and links it to problem 2.

### What dependencies send

- **serenity** uses `tracing` directly, for events and spans.
- **sqlx** sends each query as a DEBUG event, and as WARN above one second ([source][sqlx-settings]). The event has the SQL text, the duration and the row counts. The bound value did not appear in our test. sqlx carries the span to its own thread, so the event keeps the Ticket number. **[ran]**
- **axum** logs at TRACE, and at ERROR for a few problems such as a connection it can't accept ([source][axum-accept]). It opens no span per request. `tower-http` has a layer for that, behind its `trace` feature ([docs][tower-trace]).
- **rustls, tungstenite and reqwest** use the older `log` crate. `tracing-log` converts their records. A custom layer then has to call `normalized_metadata()`, or every such event appears to come from a target named `log` ([docs][tracing-log-docs]).

## Reading typed fields

A layer reads fields through the `Visit` trait, with one method per type: `u64`, `i64`, `u128`, `i128`, `f64`, `bool`, `str`, bytes, error, and `Debug` for the rest ([source][visit]). To get the fields of the surrounding spans, the layer stores them when a span opens and reads them back for each event. About 60 lines were enough, and Discord ids kept their exact value. **[ran]**

Limits that affect the design:

- **The name, level and fields of an event are fixed at compile time.** sqlx needs a five-way `match` to choose a level at run time ([source][sqlx-dynamic]). The documented maximum is [32 fields][max-fields].
- **A span's fields must be declared when it opens.** A later value needs `field::Empty` first. Recording an undeclared field does nothing, without an error ([docs][span-record]). **[ran]**
- **Lists and objects are not typed.** They arrive as `Debug` text. The `valuable` feature would change that, but it is [unstable][unstable] and needs a compiler flag.
- **A missing `Option` is not recorded at all**, so "no Ticket" and "nobody thought of it" look the same. **[ran]**
- **`%value` and `?value` arrive as text**, even for a number. **[ran]**

### Message content and secrets

- `#[instrument]` records **every argument** by default ([docs][instrument-default]). In our test it recorded a token and a message. `skip_all` with a chosen list of fields avoids it. **[ran]**
- serenity does this with its HTTP requests. `Request` holds the body ([source][serenity-request]) and is recorded by INFO spans in [`client.rs`][serenity-client], [`request.rs`][serenity-build] and [`ratelimiting.rs`][serenity-ratelimit]. Sending a message containing "private words" produced 5 spans with those words as byte numbers, readable by anyone who converts them. The token did not appear. **[ran]**
- A filter that "lets all spans through" must therefore name **our** spans, not everybody's.

## Changing levels while Rustmail runs

`reload` wraps a filter and gives a handle to replace it. With two outputs, each behind its own handle, we raised one area to DEBUG in one output, silenced the other, then went back. Each output changed alone, including for code that had already logged. **[ran]** A level that goes back by itself needs a timer of ours that calls the handle again.

Two filter types fit:

- **`Targets`** filters by area and level, and needs no extra feature. The area is the event's `target`: the module path, unless the code gives another name.
- **`EnvFilter`** can also filter by span fields. `info,[command{ticket=42}]=debug` gave the details of one Ticket only **[ran]**. It adds about 0.3 MB (see [weight](#crates-for-files-json-and-colour)).

Traps:

| Trap | Status |
|---|---|
| Replacing a whole output, filter included, through `reload` | **Confirmed.** Panics in a debug build. In a release build the new filter is silently ignored: our INFO output started receiving DEBUG. [#1629] is open. Replace the filter only, as the [docs][reload-docs] advise. **[ran]** |
| A filter that looks at field values (`event_enabled`) behind `reload` | **Confirmed.** It is never called, because [`reload` does not forward that method][reload-filter]. **[ran]** |
| One output or helper layer without a filter | **Confirmed.** The global maximum level becomes TRACE. Each disabled `debug!` then costs about 40 ns instead of 0.4 ns. **[ran]** |
| The list of enabled events staying out of date after a change | **Ruled out.** [`modify` rebuilds it][reload-modify], along with the maximum level of the `log` crate. **[ran]** |
| A panic inside `modify` | **Confirmed.** The lock is poisoned and later log calls panic. The handle panics too, instead of returning its "poisoned" error. Build the new value before calling the handle. **[ran]** |
| Levels removed at compile time (`release_max_level_*` features) | No crate in Rustmail's dependency tree turns them on. If one did, detailed logs could not be enabled live. |

## When an output is slow, full or broken

A layer is called inside the code that logs, and it can't wait asynchronously. Whatever it does is paid by that code.

### Writing directly to the terminal

| Situation | Result |
|---|---|
| Nobody reads the output (a stuck pipe, for example) | The write blocks. With 2 async workers and 2 tasks logging, a third task never ran. **[ran]** |
| Output closed or disk full | The event is lost and the caller is not told. **[ran]** |
| Same, with stderr broken too | With `log_internal_errors(true)`, **the log call panics**, because reporting the error uses `eprintln!` ([source][fmt-on-event]). That option is [on for `fmt()`][fmt-builder] and [off for `fmt::layer()`][fmt-default]. With it off, no panic. **[ran]** |

### `tracing-appender`'s non-blocking writer

It puts each line in a queue that a separate thread writes ([source][non-blocking]).

| Situation | Result |
|---|---|
| Queue full, default settings | Drops the newest line and counts it. 1,000 writes took 0.04 ms. **[ran]** |
| Queue full, `lossy(false)` | Blocks the caller. **[ran]** |
| Disk error | The line is lost and **not counted**, as [a TODO in the source][worker-todo] admits. 1,000 lines sent to a full device: counter at 0. Writing resumes once the disk works again. **[ran]** |
| The writer panics | Its thread dies for good. Later lines are dropped and counted. **[ran]** |
| Stopping normally | Waits for the queue, for about 1 second at most ([source][guard-drop]). **[ran]** |
| `std::process::exit` | The queue is lost. Of 5,000 lines, about 1,000 reached the disk. **[ran]** |
| Memory | 4 MB when empty. The default queue holds [128,000 lines][default-queue], with no limit in bytes: 44 MB when full of 300-byte lines. **[ran]** |

It carries finished bytes, so it suits the terminal and files. It doesn't suit storage, which needs typed fields.

### For our own outputs

- **A bounded queue with `try_send`** never blocks. Counting what was dropped takes one counter.
- **`tokio::sync::broadcast`** suits live viewers. A slow viewer loses the oldest events and is told how many (`Lagged(84)` in our test), without slowing the others. Sending with no viewer returns at once. **[ran]**
- **Cost**: about 3 µs to copy an event, its 2 spans and their fields into a queue, with code that wasn't optimised. **[ran]**

### A layer that panics

- The panic reaches the code that logged, as if that code had failed. **[ran]**
- If the panic hook also logs, the layer can panic again inside the hook. Rust then **aborts the whole process**. **[ran]**
- A wrapper that runs each layer inside `catch_unwind`, with a per-thread "already logging" mark that the hook checks, survived both cases. Other outputs still received the event. **[ran]**

### Logs that create logs

- With a global subscriber, a layer that logs calls itself again until the **stack overflows and the process aborts**. [The protection against this][dispatcher-fast-path] is skipped when no scoped subscriber exists, which is the normal case in production. In a test with a scoped subscriber, the same mistake goes unnoticed. The per-thread mark above fixes it. **[ran]**
- **Storing logs in SQLite through sqlx feeds itself.** Each insert is a query, which sqlx logs. With `sqlx::query` at DEBUG, one event became 3,215 in a second. Running the writing task with `NoSubscriber` changed nothing, because sqlx logs from its own thread. `disable_statement_logging()` on that connection fixed it. **[ran]**

## Following an operation

| How the work continues | Keeps the operation? **[ran]** |
|---|---|
| `.await`, `join!`, `select!` | Yes |
| `tokio::spawn`, `JoinSet::spawn` | No, unless the future has `.in_current_span()` or `.instrument(span)` |
| `spawn_blocking` | No, unless the closure uses `span.in_scope(...)` |
| Channel | No, unless the span is sent with the message |
| sqlx queries | Yes, sqlx sends the span to its thread ([source][sqlx-worker]) |
| serenity event handlers | They start with **no span at all** |

Nothing warns about a forgotten `.in_current_span()`. The event is simply recorded without its operation. A single helper for starting tasks would make the rule easier to keep.

**serenity.** Each Discord event starts one task per registered handler ([source][serenity-dispatch]). We ran serenity against a fake local gateway:

- Handlers had no current span.
- Two handlers that received the same message had nothing in common, so a shared reference has to come from us (the message or interaction id, for example).
- A panic in a handler didn't stop the client, and the next messages arrived. **[ran]**

Two more traps:

- **Never hold the guard of `span.enter()` across an `.await`.** Another task's event was recorded under the wrong Ticket. `.instrument()` and `#[instrument]` are safe ([docs][span-enter]). **[ran]**
- **A span lives as long as its last copy.** If a Command starts a timer with `.in_current_span()`, the span stays in memory until the timer ends. "The span closed" therefore doesn't mean "the operation finished", and a long timer is better given its own span with the same reference. **[ran]**

## Panics and errors

**Panics.** `std::panic::set_hook` is called for every panic, before the stack unwinds ([docs][set-hook]). The current span is still open at that point, so the event had the Ticket, the place in the code and the thread. tokio catches a panic in a task, but the hook still sees it. **[ran]** Three limits:

- A panic in a task without a span has no Ticket, which includes any handler that hasn't opened one.
- A stack overflow never reaches the hook.
- The panic text can contain data, so it needs the same care as any other field.

**Errors.** Passed as `error = &e as &dyn std::error::Error`, an error reaches the layer as an object, and the layer can walk its causes with `source()`. The `fmt` layer writes them as `error.sources`, and its JSON format does too [since 0.3.24][changelog]. **[ran]** This only works if each error type implements `source()`. An error turned into text with `%e` or `to_string()` has lost its causes.

`tracing-error` can attach the list of spans to an error when it is created, but [gives their fields as text][span-trace].

## Capturing events in tests

Each strategy ran 24 capturing tests in parallel, next to 24 tests calling the same code without capturing, 3,000 times.

| Strategy | Failed runs **[ran]** | Notes |
|---|---|---|
| A subscriber per test (`with_default`) | **49 of 3,000** | Caused by [#2874] |
| Same, with two unused subscribers kept alive | 0 of 3,000 | A workaround based on the issue |
| One global subscriber, each test in its own span | 0 of 3,000 | Also works with multi-thread runtimes |

- **[#2874]**: an event first reached at the wrong moment is marked "nobody wants it" for good. Two fixes are proposed and not merged ([#3614], [#3615]).
- **It can also happen at startup.** With 8 threads logging while the subscriber was installed, 2 runs out of 200 ended with events muted for the rest of the run. **[ran]** Install the subscriber before starting any thread, or call `rebuild_interest_cache()` afterwards, which unmuted them.
- **`set_default` covers one thread.** It works with the default `#[tokio::test]`, spawned tasks included. With `flavor = "multi_thread"` the events of spawned tasks are missed. **[ran]**
- **Two deadlocks** are reported when subscribers are created and dropped in parallel: [#3644] and [#3269]. A single global subscriber avoids that situation.
- **`tracing-test`** uses the same global approach, but [compares text][tracing-test], not typed fields.
- **cargo-nextest** runs [each test in its own process][nextest], which avoids the sharing problem.

## Crates for files, JSON and colour

**Maintenance and licence** ([crates.io](https://crates.io), 2027-01-01):

| Crate | Use | Latest | Licence |
|---|---|---|---|
| `tracing-subscriber` | Base, text, JSON, filters | 0.3.24, 2026-12 | MIT |
| `tracing-appender` | Background writer, files by time | 0.2.6, 2026-12 | MIT |
| `tracing-log` | Converts `log` records | 0.2.0, 2023-10 | MIT |
| `file-rotate` | Files by size or time | 0.9.0, 2026-11 | MIT |
| `logroller` | Files by size or time | 0.2.0, 2026-12 | MIT or Apache-2.0 |
| `tracing-rolling-file` | Files by size or time | 0.1.3, 2025-08 | MIT or Apache-2.0 |
| `nu-ansi-term` | Colours, used by `tracing-subscriber` | 0.50.3, 2025-10 | MIT |
| `anstream`, `anstyle` | Colours that adapt to the terminal | 2026-12 | MIT or Apache-2.0 |

**Weight**, on a small program that already used tokio, regex, chrono and serde_json, in release mode and stripped **[ran]**:

| Added | Size | New crates in the program |
|---|---|---|
| Base and one custom layer | +0.09 MB | 5 |
| Text, colours and `log` conversion | +0.16 MB | 9 |
| Same and JSON | +0.29 MB | 10 |
| Same as text, and `EnvFilter` | +0.48 MB | 10 |
| Everything, with `tracing-appender` | +0.90 MB | 15 |

With everything, **10 crates are missing from Rustmail's `Cargo.lock` today**: `tracing-subscriber`, `tracing-log`, `tracing-serde`, `tracing-appender`, `sharded-slab`, `thread_local`, `lazy_static`, `matchers`, `nu-ansi-term` and `symlink`. All are MIT, or MIT and Apache-2.0. The `tracing` versions already locked (0.1.44 and 0.1.36) satisfy `tracing-subscriber` 0.3.24.

**Files.** `tracing-appender` rotates [by minute, hour, day or week][rotation], and can limit the number of files but not their size. It can't keep logs "under a set size". If a new file can't be created, it [prints to stderr and keeps the old one][refresh-writer]. `rolling::daily` and similar functions panic if the folder can't be created, while the builder returns an error. `file-rotate` kept the size limit and recreated a folder deleted while running, but panics when opened in an impossible folder. **[ran]**

**JSON.** The built-in format works, with typed numbers. It writes the current span twice, in `span` and in `spans`. **[ran]**

**Colours.** `fmt` uses colours unless `NO_COLOR` is set ([source][fmt-default]). It does **not** check that the output is a terminal, so Docker logs and redirected files would contain colour codes. `std::io::IsTerminal` gives the missing check.

**Text coming from users.** `fmt` escapes terminal control codes since 0.3.20, after [RUSTSEC-2025-0055]. It does not escape line breaks in the message, or in a field recorded with `%`, so such a value can imitate another log line. A plain text field is quoted and escaped. **[ran]** Our own outputs get no protection: they receive the raw text.

## Is there a strong reason not to use `tracing`?

**None found.** serenity reports only through `tracing`, so another library would still need a `tracing` subscriber to receive its events. The alternative is the `log` bridge, which is already on in Rustmail's dependency tree: when no subscriber exists, `tracing` events become `log` records. They arrive as finished text, without typed fields and without the surrounding span. **[ran]**

In favour:

- The project is [active][tracing-repo], with releases of most crates in December 2026.
- The 0.1 API is stable. Version 0.2 exists on a branch and is [not released][tracing-readme].
- A disabled event costs about 0.4 ns. **[ran]**

Against:

- **Known bugs stay open for years.** [#1629], [#2448], [#2519] and [#2874] are all over two years old. The repository has 646 open issues and 170 open pull requests.
- **The per-output filters are the weakest part**, and fixing them [may need breaking changes][2519-hds].
- **Nothing in it protects the bot from logging.** "A failure in logging never blocks or crashes the bot" has to be built and tested by us.

The evidence favours using `tracing` for what it does well (events, spans, typed fields, dependencies) and a small layer of our own for routing, queues and protection.

## Not verified

- Windows and macOS: blocked output, closed output and colours in the Windows console.
- Real Discord traffic. serenity was run against a fake gateway with a few messages.
- The weight inside the real Rustmail binary, and a build with Rustmail's exact locked versions.
- The routing layer under heavy load, over a long time, or with levels changed from several threads.
- The two deadlocks ([#3644], [#3269]), read but not reproduced.
- `logroller`, `tracing-rolling-file`, `anstream` and `tracing-test`: read, not run. `file-rotate` was not tested on a full disk.
- Whether dependencies other than serenity put private data in their spans or events.
- Other logging libraries: only release dates and licences were looked at. None was tried.

[layer-docs]: https://docs.rs/tracing-subscriber/0.3.24/tracing_subscriber/layer/index.html
[filter-limit]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/filter/layer_filters/mod.rs#L912-L915
[filter-state]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/filter/layer_filters/mod.rs#L1108-L1206
[#1629]: https://github.com/tokio-rs/tracing/issues/1629
[#2448]: https://github.com/tokio-rs/tracing/issues/2448
[#2519]: https://github.com/tokio-rs/tracing/issues/2519
[2519-hds]: https://github.com/tokio-rs/tracing/issues/2519#issuecomment-4126774557
[#2704]: https://github.com/tokio-rs/tracing/issues/2704
[#2874]: https://github.com/tokio-rs/tracing/issues/2874
[#3269]: https://github.com/tokio-rs/tracing/issues/3269
[#3614]: https://github.com/tokio-rs/tracing/pull/3614
[#3615]: https://github.com/tokio-rs/tracing/pull/3615
[#3644]: https://github.com/tokio-rs/tracing/issues/3644
[sqlx #3751]: https://github.com/transact-rs/sqlx/issues/3751
[sqlx-logger]: https://github.com/transact-rs/sqlx/blob/v0.9.1/sqlx-core/src/logger.rs#L94-L154
[sqlx-dynamic]: https://github.com/transact-rs/sqlx/blob/v0.9.1/sqlx-core/src/logger.rs#L4-L39
[sqlx-settings]: https://github.com/transact-rs/sqlx/blob/v0.9.1/sqlx-core/src/connection.rs#L201-L209
[sqlx-worker]: https://github.com/transact-rs/sqlx/blob/v0.9.1/sqlx-sqlite/src/connection/worker.rs#L151-L152
[axum-accept]: https://github.com/tokio-rs/axum/blob/axum-v0.8.9/axum/src/serve/listener.rs#L156
[tower-trace]: https://docs.rs/tower-http/0.7.1/tower_http/trace/index.html
[tracing-log-docs]: https://docs.rs/tracing-log/0.2.0/tracing_log/trait.NormalizeEvent.html
[visit]: https://github.com/tokio-rs/tracing/blob/tracing-core-0.1.37/tracing-core/src/field.rs#L278-L341
[max-fields]: https://github.com/tokio-rs/tracing/blob/tracing-0.1.45/tracing/src/macros.rs#L565
[span-record]: https://docs.rs/tracing/0.1.45/tracing/struct.Span.html#method.record
[unstable]: https://docs.rs/tracing/0.1.45/tracing/index.html#unstable-features
[instrument-default]: https://docs.rs/tracing/0.1.45/tracing/attr.instrument.html
[serenity-request]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/request.rs#L23-L32
[serenity-build]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/request.rs#L67
[serenity-client]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/client.rs#L5213
[serenity-ratelimit]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/http/ratelimiting.rs#L181
[serenity-dispatch]: https://github.com/serenity-rs/serenity/blob/v0.12.5/src/client/dispatch.rs#L45-L89
[reload-docs]: https://docs.rs/tracing-subscriber/0.3.24/tracing_subscriber/reload/index.html
[reload-filter]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/reload.rs#L211-L255
[reload-modify]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/reload.rs#L308-L331
[fmt-on-event]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/fmt_layer.rs#L1017-L1069
[fmt-builder]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/mod.rs#L473
[fmt-default]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/src/fmt/fmt_layer.rs#L739-L755
[non-blocking]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/non_blocking.rs#L238-L263
[default-queue]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/non_blocking.rs#L67
[guard-drop]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/non_blocking.rs#L282-L302
[worker-todo]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/worker.rs#L72-L84
[rotation]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/rolling.rs#L538-L557
[refresh-writer]: https://github.com/tokio-rs/tracing/blob/tracing-appender-0.2.6/tracing-appender/src/rolling.rs#L779-L799
[dispatcher-fast-path]: https://github.com/tokio-rs/tracing/blob/tracing-core-0.1.37/tracing-core/src/dispatcher.rs#L379-L398
[span-enter]: https://docs.rs/tracing/0.1.45/tracing/struct.Span.html#method.enter
[set-hook]: https://doc.rust-lang.org/std/panic/fn.set_hook.html
[changelog]: https://github.com/tokio-rs/tracing/blob/tracing-subscriber-0.3.24/tracing-subscriber/CHANGELOG.md
[span-trace]: https://docs.rs/tracing-error/0.2.1/tracing_error/struct.SpanTrace.html#method.with_spans
[tracing-test]: https://docs.rs/tracing-test/0.2.6/tracing_test/
[nextest]: https://nexte.st/docs/design/why-process-per-test/
[RUSTSEC-2025-0055]: https://rustsec.org/advisories/RUSTSEC-2025-0055.html
[tracing-repo]: https://github.com/tokio-rs/tracing/releases
[tracing-readme]: https://github.com/tokio-rs/tracing/tree/v0.2.x
