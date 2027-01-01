# How a single binary can store and search its own logs

Research for [#612](https://github.com/Rustmail/rustmail/issues/612), part of the [application logs map](https://github.com/Rustmail/rustmail/issues/608). It gives facts and trade-offs. The decisions belong to other tickets, mainly [#622](https://github.com/Rustmail/rustmail/issues/622).

**How to read the claims.** **[ran]** marks a claim checked by running code. Everything else was read in the linked source. An **event** is one log entry. An **operation** is everything done for one Command, Ticket event or API request.

## Summary

- **All three options are fast enough to write.** At 50 events per second, none made the bot's own writes measurably slower. At 1,000, far above what we expect, only logs in the bot's database had a small effect, on a slow disk. **[ran]**
- **Cleaning up is what hurts the bot, not writing.** With the logs in the bot's own database, one large deletion blocked Ticket writes for about 3 seconds on a fast machine. On a slow one, 20 to 40% of the Ticket writes in the test gave up with `database is locked`. In a separate file, none did. **[ran]**
- **A separate SQLite file costs little and isolates a lot**: locks, damage, backups and size. It still shares the disk, so it needs a size limit.
- **Search speed depends on indexes on fields, more than on full-text search.** Among 1 million events, finding an operation by its code takes 0.03 ms with an index and 80 ms without. Searching any text without a text index takes 0.3 s, or 23 ms when limited to the last 24 hours. **[ran]**
- **Full-text indexes have a hidden cost.** When old events are trimmed all the time, most of them doubled or tripled the file until an `optimize` was run. The default one also can't find a part of a word. **[ran]**
- **SQLite can't free space on a full disk.** Even deleting events fails, because a deletion must first write. Deleting a whole file works. A size limit set in advance (`max_page_count`) still allows deletions. **[ran]**
- **Text files are the simplest and lightest to write, but weak at filters.** Searching text in 258 MB takes 74 ms. Reading the fields of every event takes 2 s, and 20 s on a slow processor. **[ran]**
- **Keeping 5,000 events in memory costs about 1.6 MB.** It works with a full disk or a read-only folder, but a restart loses everything. **[ran]**

**What the evidence favours**, if Rustmail wants filters and history that survives a restart: a separate SQLite file with indexes on the fields and no full-text index at first, plus a small memory buffer that keeps working when the disk doesn't.

## The options

Sizes are for the events described under [Measurements](#measurements). Search times are for 1 million events with the file already in the system's cache.

| | SQLite, same database | SQLite, separate file | JSON lines files | Memory only |
|---|---|---|---|---|
| Size per event | 265 B with 5 indexes, 176 B without | Same | 258 B, much less once compressed | About 330 B of memory |
| Events in 100 MB | About 380,000 | Same | About 390,000 | About 300,000 |
| Find an operation or a Ticket | Under 1 ms | Same | About 70 ms | Under 1 ms for 10,000 events |
| Find any text | 0.3 s, or 1 ms with a text index | Same | 74 ms | Under 1 ms for 10,000 events |
| Combine filters, sort, count | SQL | SQL | Code to write, 2 s to read all fields | Code to write |
| Effect on Ticket writes | Shares the single writer. Cleanup can block them | None on locks. Shares disk and processor | Same as a separate file | None |
| Remove old events | Delete in small steps, then give space back | Same, or delete the whole file | Delete the oldest file | Automatic |
| Full disk | Writes and deletions fail | Same | Writes fail, deleting a file works | Not affected |
| Damaged file | Can touch Tickets | Logs only. Can be recreated | A few lines lost | Not possible |
| Included in a copy of the bot's database | Yes | No | No | No |
| After a restart | Kept | Kept | Kept | Lost |
| Readable without Rustmail | With an SQLite tool | Same | With any text tool | No |

## Measurements

### How they were made

- **Machine**: a desktop PC with 16 threads and an NVMe SSD (btrfs, zstd compression). Other programs were building at the same time, so small differences mean nothing.
- **Software**: a Rust test program with `sqlx` 0.9.1 and SQLite 3.46.0. The database options are those Rustmail uses: WAL, `synchronous=NORMAL`, a 5-second wait for locks.
- **Events**: synthetic, 258 bytes on average as JSON: time, level, area, message, and often an operation, a Ticket, a User, other fields and an error with its causes. 28% are DEBUG, 65% INFO, 5% WARN and 2% ERROR.
- **Volume**: 1 million events, spread as one every 2 seconds on average. That is 43,000 a day, so about 23 days. **This rate is our guess**, not a measurement of a real Rustmail.
- **Slower machines** were simulated in two ways: each disk sync delayed by 30 ms plus the time to write at 20 MB/s, and one processor core limited to 25%. This is closer to a cheap server, but it isn't one. Treat these numbers as an order of magnitude.

### Writing

1 million events, in batches of 500. **[ran]**

| Storage | Size per event | Events per second | Bytes really written per event |
|---|---|---|---|
| SQLite, table only | 176 B | 237,000 | 395 |
| SQLite, 5 indexes on fields | 265 B | 39,600 | 8,200 |
| + full text on the message and causes | 290 B | 35,000 | 8,600 |
| + full text on everything | 362 B | 22,700 | 9,600 |
| + full text on everything, smallest form | 287 B | 26,300 | 8,600 |
| + parts of words, message and causes | 362 B | 19,200 | 9,700 |
| + parts of words, everything, smallest form | 402 B | 13,200 | 10,300 |
| + parts of words, everything | 891 B | 9,200 | 16,600 |
| JSON lines file | 258 B | 393,000 | 258 |

**Indexes multiply the bytes written.** Operations, Tickets and Users arrive in no order, so each batch changes many pages of 4 KB. One batch of 500 events rewrote 267 pages. **[ran]** This matters for SD cards and cheap SSDs, which wear out with writes.

**Small batches cost more.** These runs had only 20,000 events, and a larger file writes more. **[ran]**

| Events per batch | Table only | 5 indexes | 5 indexes + full text on everything | JSON lines |
|---|---|---|---|---|
| 1 | 4,800 B | 22,500 B | 52,600 B | 257 B |
| 5 | 1,700 B | 10,000 B | 17,800 B | 257 B |
| 20 | 1,100 B | 9,800 B | 12,700 B | 257 B |
| 100 | 450 B | 5,600 B | 6,800 B | 257 B |
| 500 | 390 B | 4,000 B | 4,700 B | 257 B |

At 43,000 events a day, 10 KB per event is about 430 MB written per day, against 11 MB for a text file.

### Searching

1 million events. "First time" means that the file wasn't in the system's cache. **[ran]**

| Search | SQLite, 5 indexes | First time | Slow processor | JSON lines |
|---|---|---|---|---|
| Newest 100 | 0.2 ms | 2 ms | 0.2 ms | Not measured |
| One operation | 0.03 ms (80 ms without index) | 0.8 ms | 0.1 ms | About 70 ms |
| Newest 100 of a Ticket | 0.25 ms (39 ms without index) | 5 ms | 0.3 ms | About 70 ms or less |
| WARN and above, last 24 hours | 0.3 ms | 7 ms | 0.3 ms | Not measured |
| Common text, newest 100 | 7 ms | 81 ms | 9 ms | 2.5 ms |
| Rare or absent text | 280 ms | 4 s | 1.5 to 4 s | 74 ms, 0.3 s when slow |
| Absent text, last 24 hours only | 23 ms | 186 ms | 0.4 s | Not measured |
| A field without its own index | 430 ms | 4.3 s | 2.5 s | 2 s, 20 s when slow |
| Count events per level | 276 ms | 450 ms | 3.5 s | Not measured |

With a full-text index, every text search took under 2 ms, and under 50 ms the first time. Counting matches was slower, up to 0.6 s the first time. **[ran]**

At 100,000 events (2 to 3 days at our guessed rate), a search for any text takes 28 ms in SQLite, 0.4 s the first time, and 7 ms in text files. **[ran]**

## SQLite

### Same database or separate file

**SQLite allows one writer at a time per file.** Readers don't block the writer, and the writer doesn't block them ([WAL][wal]). So logs in the bot's database wait in the same queue as Ticket messages. Logs in another file have their own queue.

The test ran about 20 Ticket writes per second next to the logs. "Slow" counts Ticket writes that took more than 100 ms. **[ran]**

| What the logs do | Fast machine: slow / longest | Slow disk: slow / longest |
|---|---|---|
| No logs at all | 0 of 277 / 35 ms | 8 of 277 / 0.6 s |
| 50 events/s, same database | 0 / 19 ms | 7 to 9 / 0.6 s |
| 50 events/s, separate file | 0 / 22 ms | 10 / 0.6 s |
| 50 events/s, text file | 0 / 19 ms | 7 to 17 / 0.9 s |
| 1,000 events/s, same database | 0 / 55 ms | 12 to 18 / 1.0 s |
| 1,000 events/s, separate file | 0 / 25 ms | 8 to 9 / 0.6 s |
| 1,000 events/s, text file | 0 / 35 ms | 8 / 0.6 s |
| Delete 500,000 events at once, same database | 63 / **3.7 s** | 69 / **3.2 s** |
| Same, separate file | 0 / 21 ms | 8 / 0.6 s |
| Delete them 5,000 at a time, same database | 10 / 0.4 s | 19 / 0.8 s |
| Same, separate file | 0 / 21 ms | 9 / 0.8 s |
| `VACUUM`, same database | 23 / **1.5 s** | 132 / **17 s**, and about 100 writes failed |
| Same, separate file | 0 / 86 ms | 9 / 0.5 s |

With the slow disk and the slow processor together, deleting 500,000 events at once from the shared database made 100 to 195 of 517 Ticket writes fail after 5 seconds, in two runs. Smaller deletions avoided the failures, and steps of 500 events gave the shortest waits. With a separate file, no Ticket write failed in any run. Normal log writes were too noisy on that setup to compare. **[ran]**

**A large deletion still blocks the log writer itself**, even in a separate file. In the same test it gave up on 3 batches after 5 seconds. So deletions should stay small there too, and events that wait need a place in memory with a limit. **[ran]**

What else a separate file changes:

| | Consequence |
|---|---|
| Damage | SQLite damage is per file, so Tickets are not touched. The log file can be deleted and recreated, as Sonarr does ([source][sonarr-db]) |
| Backups | Logs are not in a copy of the bot's database, which also stays small |
| Startup | It can open before the bot's database, so it can record why that one failed |
| Atomic writes | One transaction over two files in WAL mode is atomic in each file, but not across both after a crash ([WAL][wal]). Logs don't seem to need this |
| `query!` macros | Checking queries of two databases needs one crate per database ([`query!`][sqlx-query]). The `query()` function works without that check. Migrations need a second set |
| Files | Up to three more: the database, `-wal` and `-shm`. They belong together: a copy without the `-wal` can lose recent data ([how to corrupt][corrupt]) |

### Writing in batches

- **Group events.** One transaction per event writes 2 to 10 times more than batches of 20 to 100 (see above).
- **A batch in memory is lost** if the process is killed. Waiting one second means losing at most about one second of events, often the most interesting ones. Writing at once when an ERROR arrives reduces this.
- **What was committed survives a crash of the bot.** With `synchronous=NORMAL`, a power cut can lose the last commits but doesn't damage the file ([`synchronous`][pragma]). 12 forced kills during writing left the file intact each time. **[ran]** A power cut was not tested.
- **Some commits are slower.** About every 4 MB, one commit also copies the WAL into the database, a "checkpoint" ([WAL][wal]).
- **`sqlx` logs its own statements**, through `tracing`, at DEBUG, and at WARN when they take over 1 second ([source][sqlx-logger]). A log store that uses `sqlx` would log itself, in a loop. Turn it off on that connection with [`disable_statement_logging`][sqlx-connect], or ignore events that come from the store.

### Searching

Three ways to search text:

| | How | Finds | Cost |
|---|---|---|---|
| No index | `LIKE '%text%'` | Any part of any field | Reads every event until enough are found |
| Full text, default | FTS5 `unicode61` | Whole words and starts of words, not a part inside a word **[ran]** | 20 to 100 B per event |
| Full text, trigram | FTS5 `trigram` | Any part of 3 characters or more ([FTS5][fts5]) | 100 to 630 B per event |

- **A time limit makes the first way usable.** Searching the last 24 hours first, then offering to go further, stays quick even on a slow machine.
- **Long searches must be stopped by us.** When the code stops waiting for a query, `sqlx` lets SQLite finish it, and the connection stays busy. A "progress handler" stopped a search after 30 ms as asked. **[ran]**
- **A long read delays the cleanup of the WAL**, which then grows ([WAL][wal]). Short, paged queries avoid it.
- **Indexes can skip empty fields**, with `WHERE ticket IS NOT NULL`, and a search for one Ticket still uses them ([partial indexes][partial]). The tests used this. **[ran]**

### Giving space back

Deleting events doesn't make the file smaller. The space is reused for new events ([`auto_vacuum`][pragma]). So a log with a steady size never needs to shrink. Shrinking matters after lowering the limit or after a burst.

Deleting half of 1 million events, in the 265 MB file with 5 indexes: **[ran]**

| Step | Time | Longest lock | Effect |
|---|---|---|---|
| Delete in one transaction | 3.7 s | 3.7 s | File still 265 MB, WAL grows to 134 MB |
| Delete 5,000 at a time | 8.3 s | 0.6 s | File still 265 MB, WAL at 5.5 MB |
| `VACUUM` | 1.5 s | All of it | 127 MB. WAL grows to 127 MB |
| `incremental_vacuum(1000)`, 31 times | 7 s | 0.3 s | 142 MB |

- **`VACUUM` needs free space**, up to twice the size of the file ([docs][vacuum]). It can't help on an almost full disk.
- **`incremental_vacuum` must be chosen when the file is created**, or a full `VACUUM` is needed to turn it on ([`auto_vacuum`][pragma]).
- **Deleted text can stay in the file** until it is overwritten. `VACUUM` removes it, and `secure_delete` overwrites it at once ([pragmas][pragma]). Full-text indexes need their own `secure-delete` option ([FTS5][fts5]).

**Full-text indexes grow when events are trimmed.** FTS5 doesn't remove deleted text at once: it waits until parts of its index are merged ([FTS5][fts5]). The test kept the newest 100,000 events while 600,000 passed through: **[ran]**

| Index | File when first full | At the end | After `optimize` |
|---|---|---|---|
| 5 indexes, no full text | 26 MB | 28 MB | Not needed |
| Full text on message and causes | 29 MB | 39 MB | 30 MB |
| Same, "contentless-delete" form | 29 MB | 32 MB | 30 MB |
| Full text on everything | 36 MB | 79 MB | 37 MB |
| Trigram on message and causes | 36 MB | 88 MB | 37 MB |
| Trigram on everything, smallest form | 40 MB | 110 MB | 41 MB |

`optimize` took 0.04 to 1.3 s here. A size limit has to count this growth.

## Files

**Rotation.** Two limits are needed: a size per file and a number of files. Limits by time alone don't bound the size, as AdGuard Home users found out ([#4284][adguard-4284]). `tracing-appender` rotates by time only: [rotation by size][appender-size] has been requested since 2022. Its background writer also ignores write errors silently ([source][appender-worker]). Rotation by size would be our code or another crate. [The `tracing` research](https://github.com/Rustmail/rustmail/issues/609) compares the crates.

**Searching without an index.** Reading text is fast: 258 MB in 74 ms, or 0.3 s on the slow processor. Understanding each line as JSON is about 27 times slower. So a search should first compare the raw text, then read only the lines that match. **[ran]** Reading the newest file first makes common searches almost instant.

**Compression.** Old files shrank to about 11% of their size, and searching them took about 3 times longer. **[ran]** Our synthetic events repeat themselves, so expect less on real ones.

**Reading while writing** works, with two precautions:

- **The last line can be incomplete.** With a writer that never stopped, 3% of the reads ended in the middle of a line. **[ran]** The reader must ignore the end until the line break arrives.
- **The file can be rotated while it is read.** Rust opens files on Windows so that others can still rename or delete them ([docs][rust-share]). This was not tested.

**Surviving a crash.** 12 forced kills left no unreadable line among 136,800. **[ran]** To survive a power cut, each batch must be synced, which took about 3 ms here. **[ran]**

## Memory only

Exact memory used by a ring buffer, which drops the oldest event when full: **[ran]**

| Events | Memory | Reading all of them to search text |
|---|---|---|
| 1,000 | 0.3 MB | 0.05 ms |
| 5,000 | 1.6 MB | 0.4 ms |
| 10,000 | 3.3 MB | 0.7 ms |
| 100,000 | 33 MB | 7 ms |

An event with a long error takes more, so the limit should count bytes, not only events.

**What a restart loses: everything.** That includes the events just before a crash, an update or a restart of the container. At our guessed rate, 5,000 events cover less than 3 hours, and much less during an outage that writes many errors. Starting and stopping the bot from the panel keeps the same process, so the buffer survives that.

**Where it helps next to another storage:**

- Live view in the panel without reading the disk.
- The last events stay visible when the disk is full, read-only or damaged.
- It can hold events written before the storage is open. So a wrong token at startup can still be shown, as long as the panel itself runs.

## When something goes wrong

### Full disk

Tested on small disks in memory that were really full. **[ran]**

| | SQLite | JSON lines |
|---|---|---|
| New events | Fail with code 13, "database or disk is full" | Fail. A batch can be written halfway |
| Reading | Works | Works |
| Deleting old events | **Fails too** | Deleting a whole file works |
| Opening the existing file | Works, except with one `sqlx` option, see below | Works |
| Creating a new file | Fails | The file is created, but stays empty |
| After space is freed | Works again on the same connection, file intact | Works again, but the next event is glued to the cut line and lost with it |

- **The bot's own writes fail as well**, whatever the log storage is. So logs must never use the last space of the disk.
- **SQLite may fail later than the disk.** When the WAL already has its normal size, it reuses that space. 40 to 100 small batches still went through before the first failure.
- **A cut line is easy to isolate**: start the first write after an error with a line break.
- **`max_page_count` is a good safety limit.** At the limit, new events fail with the same code 13, but deletions work, and new events work again after them. The limit is not stored in the file: each connection must set it. It doesn't count the WAL.
- **`auto_vacuum` in `sqlx` writes to the file each time it opens**, so opening fails on a full disk or a read-only volume. Setting it only when the file is created avoids this.

### Read-only folder

**[ran]**

| | Folder not writable | Whole volume read-only |
|---|---|---|
| New database | Fails, code 14 | Fails, code 14 |
| Existing database, closed properly | Fails, code 1544 | Fails, code 14, **even for reading** |
| Existing database with its `-wal` and `-shm` files | Works | Reading works, writing fails with code 8 |
| New text file | Permission denied | Read-only file system |

In WAL mode, SQLite needs to create files next to the database even to read it. Otherwise it must be opened as [`immutable`][wal], which was not tested.

### Damaged file

**[ran]**

| Damage | What SQLite says |
|---|---|
| Start of the file overwritten | Fails to open, code 26, "file is not a database" |
| File cut in half | Fails to open, code 11, "malformed" |
| Some pages in the middle overwritten | **Opens, and the newest 100 events can be read.** New events and full reads fail with code 11 |
| File emptied | Opens as a new database, without tables |
| `-wal` overwritten | Opens, without the last 500 events and without any error |

So checking at startup is not enough: a code 11 can also come later, from any write. `quick_check` took 0.2 s for the file with indexes after deletions (142 MB), and 3 to 8 s with large text indexes.

SQLite's recovery tool saves what it can, but [its documentation][recovery] says that the result may be wrong. Sonarr deletes a damaged log database and starts again ([source][sonarr-db]). Home Assistant renames its damaged history database, keeps it, and starts a new one ([source][ha-util]). In a text file, damage only touches the lines it covers.

### Docker

The image only keeps two paths: `/app/db` and `/app/config.toml`. Logs stored elsewhere disappear when the container is recreated, which every update does. So stored logs belong in `/app/db`, next to the bot's database. They then **share its free space**, and a limit on their size protects the Tickets.

SQLite's WAL mode doesn't work on a network folder ([WAL][wal]). That is already true for the bot's database.

## With an external database

[#443](https://github.com/Rustmail/rustmail/issues/443) only says "Add the option for externaly manage rustmail database." [ADR 0004](https://github.com/Rustmail/rustmail/blob/main/docs/adr/0004-embedded-sqlite.md) keeps SQLite as the default. PostgreSQL is used below as the example.

| | Logs stay local | Logs go to the external database |
|---|---|---|
| External database unreachable | Logs still work, **and can record the outage** | Nothing can be stored. A buffer is needed, and this is when logs matter most |
| Code | One way to store and search | Two: full text, cleanup and sizes all differ |
| Several copies of Rustmail | One log per machine | All in one place |
| Machine without a disk to keep | Logs are lost | Logs are kept |
| Cost of each batch | A local write | A network request |

What differs in PostgreSQL:

- **Parts of words** need the `pg_trgm` extension ([docs][pg-trgm]), not FTS5.
- **Giving space back**: a normal `VACUUM` mostly keeps the space for reuse, and `VACUUM FULL` locks the table ([docs][pg-vacuum]).
- **Old events** can be removed by dropping a partition, which is far faster than deleting rows ([docs][pg-partition]). SQLite has no partitions.

Sonarr supports PostgreSQL and still keeps its logs in a **second** database there ([source][sonarr-conn]). A separate log storage leaves both choices open for #443. Logs inside the bot's database would have to move with it.

## What comparable applications do

Read in their source at a fixed commit. None was run.

| Application | Logs are kept in | Limits | Visible in the interface |
|---|---|---|---|
| Sonarr | Separate SQLite file, INFO and above, plus text files | 7 days, then `VACUUM` ([source][sonarr-trim]). Files of 1 MB | Yes, read from the database |
| Home Assistant | Last 50 warnings and errors in memory, repeated ones counted ([source][ha-syslog]), plus a text file | 50 entries. The file has no size limit | Yes, the 50 entries |
| Pi-hole | Ring buffer of 512 messages in memory ([source][pihole-log]), plus a text file | 512 messages | Live view |
| Nextcloud | JSON lines file | 100 MB, one old file ([source][nc-sample]) | Yes, with a search over the newest 100,000 messages ([source][nc-iter]) |
| Jellyfin | Text files | 3 kept, 100 MB each ([source][jf-log]) | No, a list of files to open |
| Gitea | Text files | 256 MB each, 7 days, compressed ([source][gitea-ini]) | No. [Requested since 2016][gitea-15] |
| Uptime Kuma | `error.log` in the data folder | None ([source][kuma-server]) | Not checked |

Two other applications store many small entries, which are not logs but have the same problem:

| Application | Kept in | Limits |
|---|---|---|
| AdGuard Home, DNS queries | JSON lines, 1,000 entries in memory first ([source][adguard-qlog]) | 90 days by default, no size limit |
| Pi-hole, DNS queries | SQLite, saved every 60 seconds | 91 days, deleted 10,000 at a time, at night ([source][pihole-query]) |

**Known problems, and what they teach:**

- **No size limit fills disks.** AdGuard Home users report files of 9 to 30 GB ([#4284][adguard-4284], [#8707][adguard-8707]). Home Assistant's log filled a disk too ([#16245][ha-16245]).
- **Logging an error of the log itself loops.** Uptime Kuma wrote a 6 GB `error.log` that way ([#6129][kuma-6129]).
- **Cleanup in the main database freezes the application.** In Uptime Kuma, shrinking the database blocked everything, and monitored sites looked down ([#2470][kuma-2470]). It now gives back 200 pages every 5 minutes ([source][kuma-vacuum]).
- **A full disk blocks its own repair.** Uptime Kuma couldn't delete its history because the disk was full ([#4581][kuma-4581]).
- **Rare searches in text files are slow on small machines**: minutes on routers in AdGuard Home ([#5367][adguard-5367], [#8820][adguard-8820]). Its developers discussed a move to SQLite ([#2290][adguard-2290]).
- **One broken line can hide everything**, if the reader stops there ([AdGuard Home #1143][adguard-1143]).
- **Events waiting in memory confuse people** who open the file and don't find them ([AdGuard Home #8485][adguard-8485]).
- **Sending too many events freezes the browser** ([Nextcloud #1262][nc-1262], [#1395][nc-1395]).
- **A damaged log must not stop the application.** Sonarr refuses to start on a damaged main database, but recreates the log database ([source][sonarr-db]). Pi-hole stops using its damaged database and keeps running ([source][pihole-common]).

## Not verified

- **Real volume and real events.** The rate, the sizes and the share of each level are guesses.
- **Real small hardware.** No ARM board, SD card or cheap server was used. The slow machine was simulated.
- **Long runs.** The longest lasted a few minutes. Months of use were not reproduced.
- **Power cuts.** Only forced kills of the process were tested.
- **Windows and macOS**, including reading and rotating a file at the same time.
- **Docker itself.** No container was started. Read-only and full disks were tested without Docker.
- **Network folders**, for SQLite and for text files.
- **Recovery of a damaged SQLite file**, and opening one as `immutable`.
- **PostgreSQL and MySQL.** Only PostgreSQL's documentation was read, and nothing was run.
- **The other applications.** Their code and issues were read. The problems are as users reported them.

[wal]: https://www.sqlite.org/wal.html
[pragma]: https://www.sqlite.org/pragma.html
[fts5]: https://www.sqlite.org/fts5.html
[vacuum]: https://www.sqlite.org/lang_vacuum.html
[corrupt]: https://www.sqlite.org/howtocorrupt.html
[recovery]: https://www.sqlite.org/recovery.html
[partial]: https://www.sqlite.org/partialindex.html
[sqlx-query]: https://docs.rs/sqlx/0.9.1/sqlx/macro.query.html
[sqlx-logger]: https://github.com/launchbadge/sqlx/blob/v0.9.1/sqlx-core/src/logger.rs
[sqlx-connect]: https://docs.rs/sqlx/0.9.1/sqlx/trait.ConnectOptions.html
[appender-size]: https://github.com/tokio-rs/tracing/issues/1940
[appender-worker]: https://docs.rs/crate/tracing-appender/0.2.6/source/src/worker.rs
[rust-share]: https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html
[pg-trgm]: https://www.postgresql.org/docs/current/pgtrgm.html
[pg-vacuum]: https://www.postgresql.org/docs/current/sql-vacuum.html
[pg-partition]: https://www.postgresql.org/docs/current/ddl-partitioning.html
[sonarr-db]: https://github.com/Sonarr/Sonarr/blob/47a64489a6ae17e73057a2b7b5fb7970b8b16323/src/NzbDrone.Core/Datastore/DbFactory.cs
[sonarr-trim]: https://github.com/Sonarr/Sonarr/blob/47a64489a6ae17e73057a2b7b5fb7970b8b16323/src/NzbDrone.Core/Instrumentation/LogRepository.cs
[sonarr-conn]: https://github.com/Sonarr/Sonarr/blob/47a64489a6ae17e73057a2b7b5fb7970b8b16323/src/NzbDrone.Core/Datastore/ConnectionStringFactory.cs
[ha-util]: https://github.com/home-assistant/core/blob/748e2811537c0bcb49e15079de08e43a29013a0f/homeassistant/components/recorder/util.py
[ha-syslog]: https://github.com/home-assistant/core/blob/748e2811537c0bcb49e15079de08e43a29013a0f/homeassistant/components/system_log/__init__.py
[ha-16245]: https://github.com/home-assistant/core/issues/16245
[pihole-log]: https://github.com/pi-hole/FTL/blob/c7990ff1a8668670d64315e00875e6111fb554fa/src/log.h
[pihole-query]: https://github.com/pi-hole/FTL/blob/c7990ff1a8668670d64315e00875e6111fb554fa/src/database/database-thread.c
[pihole-common]: https://github.com/pi-hole/FTL/blob/c7990ff1a8668670d64315e00875e6111fb554fa/src/database/common.c
[nc-sample]: https://github.com/nextcloud/server/blob/75089ca7d2b9b047a74c9fb628a654a37d9acfbf/config/config.sample.php
[nc-iter]: https://github.com/nextcloud/logreader/blob/429b4c180ea80c4e73765750efafaae54033b5da/lib/Controller/LogController.php
[nc-1262]: https://github.com/nextcloud/logreader/issues/1262
[nc-1395]: https://github.com/nextcloud/logreader/issues/1395
[jf-log]: https://github.com/jellyfin/jellyfin/blob/208076efc56bcabe0168e56a6fca7d0262cf08dd/Jellyfin.Server/Resources/Configuration/logging.json
[gitea-ini]: https://github.com/go-gitea/gitea/blob/964f977258946ef6a63dab1c2deed94edd236330/custom/conf/app.example.ini
[gitea-15]: https://github.com/go-gitea/gitea/issues/15
[kuma-server]: https://github.com/louislam/uptime-kuma/blob/f890e8941de7c53c782f225b5ed4012b097bd699/server/uptime-kuma-server.ts
[kuma-vacuum]: https://github.com/louislam/uptime-kuma/blob/f890e8941de7c53c782f225b5ed4012b097bd699/server/jobs/incremental-vacuum.js
[kuma-6129]: https://github.com/louislam/uptime-kuma/issues/6129
[kuma-2470]: https://github.com/louislam/uptime-kuma/issues/2470
[kuma-4581]: https://github.com/louislam/uptime-kuma/issues/4581
[adguard-qlog]: https://github.com/AdguardTeam/AdGuardHome/tree/e5cfd23606c70f368a4a1c8ed4674ee839b2db88/internal/querylog
[adguard-4284]: https://github.com/AdguardTeam/AdGuardHome/issues/4284
[adguard-8707]: https://github.com/AdguardTeam/AdGuardHome/issues/8707
[adguard-5367]: https://github.com/AdguardTeam/AdGuardHome/issues/5367
[adguard-8820]: https://github.com/AdguardTeam/AdGuardHome/issues/8820
[adguard-2290]: https://github.com/AdguardTeam/AdGuardHome/issues/2290
[adguard-1143]: https://github.com/AdguardTeam/AdGuardHome/issues/1143
[adguard-8485]: https://github.com/AdguardTeam/AdGuardHome/issues/8485
