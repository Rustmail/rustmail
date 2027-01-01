# How other tools show and stream logs in a browser

Research for ticket #613. Question: what works, and what goes wrong, in log pages people already use?

This file gives facts and trade-offs. The decisions belong to other tickets. Sources were read on 1 January 2027.

**[run]** marks a claim that was checked by running code; the setup is described in [How the checks were run](#how-the-checks-were-run). Other claims link to their source; claims about a tool without a link of their own come from the source linked next to that tool in the first table. Sentences that start with "Our reading" are conclusions, not facts from a source.

Words: an *event* is one log entry, a *level* is its importance (error, warning, info...), *following* means that the page shows new events as they arrive.

## Summary

1. **Server-sent events fit the job, which is one-way.** They passed through nginx, Caddy and Traefik with ordinary settings, and the panel's session cookie is sent without extra work **[run]**. WebSocket needs two extra headers in nginx, and the nginx example in Rustmail's documentation does not have them.
2. **The browser's own reconnection is not enough.** It works when a stream simply ends. If the answer is an error, for example a 502 from the proxy while Rustmail restarts, the browser gives up for good **[run]**. The page must then open a new connection itself.
3. **Nothing missed and nothing repeated requires an increasing id on each event, and stored events to replay from.** When the missed events no longer exist, the page needs a visible "some events are missing" line.
4. **Compression can hold events back.** Rustmail's compression layer skips server-sent events, but not other kinds of stream: with the versions locked today, those arrive all at once at the end **[run]**.
5. **A quiet stream is cut after 60 seconds by nginx's default settings.** A small keep-alive message every 15 seconds prevents it **[run]**.
6. **An open stream blocks a clean shutdown**, and its session is checked only when it opens, unless the server does something about both. The shutdown part was seen in a test **[run]**.
7. **In Yew, the cost of a long list is mostly comparing rows, not drawing them.** With 5,000 plain rows, adding 20 took about 0.4 s. Grouping rows in blocks of 100, or keeping only the visible rows, brought it down to the smallest delay the test could measure, or close to it **[run]**.
8. **Plain text search plus clickable filters asks the least of people.** Studies of web search found that few people use operators, and that many misread AND and OR.
9. **Newest first or oldest first is also an accessibility choice.** The `log` role for screen readers expects new entries at the end.

## What existing log pages offer

"Not checked" means that we did not look, not that the feature is missing.

| Tool | New events | Pause | Search | Filters | One event in detail | Repeated events | Phones |
|---|---|---|---|---|---|---|---|
| [Dozzle](https://github.com/amir20/dozzle/tree/v11.6.7) 11.6 (container logs) | Live, server-sent events | Scrolling up pauses; a button returns to the end | Text or regular expression, run on the server; can be inverted; kept in the page address | Level, output stream | Fields in the line; link to a line | Identical lines in a row become one, with ×N | Yes: back button, smaller search box |
| [Home Assistant](https://github.com/home-assistant/frontend/tree/20261125.7/src/panels/config/logs), summary | Manual refresh | Not needed | Plain text | Level and integration, with counts | Dialog | One entry with a count and the first time | Yes: filter pane folds into a chip |
| Home Assistant, raw log | Live, streamed `fetch` | Scrolling up; "scroll down" button when new lines exist | Plain text, with 3 lines of context around each match | Choice of system start | None, text only | None | Line wrapping can be switched |
| [Portainer](https://github.com/portainer/portainer/tree/2.45.6/app/docker/components/log-viewer) 2.45 (container logs) | Asks again every 3 s | "Auto-refresh" switch | Plain text, only in the lines already loaded | Start time, number of lines | None, text only | None | Not checked |
| [Sonarr](https://github.com/Sonarr/Sonarr/tree/47a64489a6ae17e73057a2b7b5fb7970b8b16323/frontend/src/System/Events) (events page) | Manual refresh | Not needed | None | Level | Dialog with message and exception | None | Not checked |
| [Grafana Explore](https://grafana.com/docs/grafana/latest/visualizations/explore/logs-integration/) | Live tail | Pause, Resume and Stop buttons; scrolling also pauses | Query language, or a visual builder; text search in displayed lines | Level, any field | Panel with "filter for" and "filter out" on each field | Exact, same but for numbers, or same punctuation | Not checked |
| [Seq](https://datalust.co/docs/the-seq-query-language) 2026.2 | Not checked | Not checked | Plain text, or an SQL-like expression in the same box | Saved filters ("signals") applied with a click | Fields open under the event; each can be added to the filter | Not checked | Not checked |
| [Pterodactyl](https://github.com/pterodactyl/panel/blob/v2.0.0/resources/scripts/components/server/WebsocketHandler.tsx) 2.0 (game server console) | Live, WebSocket | Scrolling up | Not checked | None | None, text only | None | Needed its own code for touch scrolling |

## Ways to send new events to the page

| | Server-sent events | WebSocket | Polling (ask again every few seconds) |
|---|---|---|---|
| Direction | Server to page only | Both | Page asks, server answers |
| Delay | None seen **[run]** | None seen **[run]** | Up to the interval; Portainer uses [3 s](https://github.com/portainer/portainer/blob/2.45.6/app/docker/views/containers/logs/containerLogsController.js) |
| nginx | Passed with Rustmail's documented settings **[run]** | [Needs `Upgrade` and `Connection` headers](https://nginx.org/en/docs/http/websocket.html) | Works |
| Nginx Proxy Manager | No special switch found in its [template](https://github.com/NginxProxyManager/nginx-proxy-manager/blob/v2.17.1/backend/templates/proxy_host.conf) | Needs "Websockets Support" turned on for the host | Works |
| Caddy | Passed **[run]**; [sent at once by design](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy#streaming) | Supported with no setting | Works |
| Traefik | Passed **[run]** | Not run | Works |
| Silence | nginx cuts at 60 s without keep-alive **[run]** | [Same 60 s limit](https://nginx.org/en/docs/http/websocket.html); pings reset it | No long connection |
| Session cookie | Sent by the browser **[run]** | Sent by the browser; the server [should also check `Origin`](https://www.rfc-editor.org/rfc/rfc6455.html#section-10.2) | Sent by the browser |
| Session ends or rights removed | Checked at opening; the server must check again | Same | Checked on every request |
| Compression in Rustmail | Skipped by default **[run]** | Not affected **[run]** | Works normally |
| Reconnecting | By the browser after a clean end, never after an HTTP error **[run]** | [All by hand](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API) | The next request is the retry |
| Resuming | [`Last-Event-ID` header](https://html.spec.whatwg.org/multipage/server-sent-events.html#the-last-event-id-header) is built in | By hand | "Events after id N" |
| Many open tabs over plain HTTP | [6 connections per browser and site](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events); the seventh request waits **[run]** | Not counted in that limit in our reading; not run | No long connection |
| Already available in Rustmail | [`axum::response::sse`](https://docs.rs/axum/0.8.9/axum/response/sse/index.html); [`gloo-net` `EventSource`](https://docs.rs/gloo-net/0.8.0/gloo_net/eventsource/futures/) | axum's `ws` feature is off; `gloo-net` has a client | Yes |

## 1. Log pages of other tools

### What works

- **Pausing by scrolling.** In [Dozzle](https://github.com/amir20/dozzle/blob/v11.6.7/assets/components/logs/ScrollableView.vue), [Home Assistant](https://github.com/home-assistant/frontend/blob/20261125.7/src/panels/config/logs/error-log-card.ts) and [Grafana](https://grafana.com/docs/grafana/latest/visualizations/explore/logs-integration/), moving away from the newest line is enough to stop following. A button returns to it, and it changes when new lines are waiting. Grafana also has a visible Pause button.
- **Two views for two needs.** Home Assistant opens on a [summary](https://www.home-assistant.io/integrations/system_log/) that holds only the last 50 errors and warnings, grouped, and keeps the full raw log behind a menu.
- **Filters that show what they would return.** Home Assistant shows a [count next to each level](https://github.com/home-assistant/frontend/blob/20261125.7/src/panels/config/logs/ha-filter-log-levels.ts).
- **Filtering from an event.** In Grafana and [Seq](https://datalust.co/docs/the-seq-query-language), a field of an open event can be added to the filter or excluded with a click. Nobody has to know the field's name.
- **Seeing around a match.** Grafana shows the lines before and after a result. Home Assistant shows 3 lines around each match, with a button for the hidden ones.
- **A link to one line.** Dozzle and Grafana both have it, and Dozzle keeps the search in the page address, so a view can be shared.
- **More detail for a short time.** Home Assistant has [Enable debug logging](https://www.home-assistant.io/docs/configuration/troubleshooting/#enabling-debug-logging) for one integration: turn it on, repeat the problem, turn it off, and the log is offered as a download. It turns itself off after the second restart. Its documentation warns that debug logs "often contain more sensitive information".
- **Updating in groups.** Dozzle collects incoming lines and [updates the page a few times per second](https://github.com/amir20/dozzle/blob/v11.6.7/assets/composable/logs/eventStreams.ts), not once per line.

### What goes wrong

- **Searching only what is loaded.** Portainer's search covers the lines already on the page, [100 by default](https://github.com/portainer/portainer/blob/2.45.6/app/docker/views/containers/logs/containerLogsController.js). "No result" does not mean that the event does not exist.
- **Live updates that stop quietly.** Portainer's polling stops at the first error.
- **Unlimited pages.** Dozzle keeps [400 lines by default](https://github.com/amir20/dozzle/blob/v11.6.7/assets/stores/config.ts). When the reader has scrolled up, it does not move the text: it puts [one "skipped" entry](https://github.com/amir20/dozzle/blob/v11.6.7/assets/composable/logs/logWindow.ts) in the list, which can be opened.
- **Repeats that fill the page.** Dozzle only merges *identical* lines *in a row*. Messages that differ by an id or a duration need the looser comparison that Grafana calls ["numbers"](https://grafana.com/docs/grafana/latest/visualizations/explore/logs-integration/). Our reading: with structured events, the event's name or its message without the field values is a better key than the text.
- **A terminal in the page.** Pterodactyl shows a real terminal. It needed [its own code](https://github.com/pterodactyl/panel/tree/v2.0.0/resources/scripts/components/server) for touch scrolling, for selecting text and for keeping the reader's position.

### Phones

- Home Assistant folds its filter pane into a chip on narrow screens. Dozzle shrinks its search box, adds a back button, removes hover effects on touch screens and respects the [safe area](https://github.com/amir20/dozzle/blob/v11.6.7/assets/components/logs/ScrollableView.vue) at the bottom of the screen.
- WCAG 2.2 asks that content works at a width of [320 CSS pixels](https://www.w3.org/TR/WCAG22/#reflow) without scrolling in two directions. Data tables are an exception, but not the text inside each cell. Targets should measure at least [24 by 24 CSS pixels](https://www.w3.org/TR/WCAG22/#target-size-minimum).
- Our reading: a table with fixed columns leaves too little room for the message on a phone. The usual answer is to stack time, level and area above the message.

## 2. Search that people understand

| Form | Example | Used by | Trade-off |
|---|---|---|---|
| Plain text | `connection closed` | Most of the tools above | Nothing to learn. Cannot say "only errors" |
| Buttons, lists and chips | Level: Error, Area: Tickets | Home Assistant, Sonarr, Grafana | Visible and hard to misuse. Limited to the fields offered |
| `name:value` in the box | `from: in: has:` | [Discord](https://support.discord.com/hc/en-us/articles/115000468588-How-to-Use-Search-on-Discord) | Quick once known. Discord also offers each one as a button |
| Plain text that can grow into a field query | `timeout`, then `level: error` | [Kibana (KQL)](https://www.elastic.co/docs/explore-analyze/query-filter/languages/kql), Seq | One box for everybody. Needs clear rules for text that looks like a query |
| Regular expression | `time(d )?out` | [Dozzle](https://dozzle.dev/guide/faq), Seq | For programmers. An unfinished expression is an error while typing |
| Query language | LogQL, SQL | Grafana, Seq, [Dozzle (beta)](https://github.com/amir20/dozzle/blob/v11.6.7/docs/guide/sql-engine.md) | Powerful. Has to be learned |

Facts about ordinary users:

- A review of research on search says that "most users have difficulty specifying queries in Boolean format and often misjudge what the results will be". Many English speakers read AND as "more results" and OR as "one or the other". ([Hearst, *Search User Interfaces*, section 4.4](https://searchuserinterfaces.com/book/sui_ch4_query_specification.html))
- In the query logs reviewed there, 1.1% of queries used one of the four main web operators (quotes, `+`, `-`, `site:`), and 8.7% of people used one at least once in 13 weeks. Quotes are the best known. One person put `-` in front of a word by accident and lost every good result. (Same source.)
- Nielsen Norman Group found the same: people [rarely use advanced search](https://www.nngroup.com/articles/incompetent-search-skills/), and often use it wrongly.
- These studies are from 1984 to 2011 and are about web search, not logs. We found no study of log search by people who don't write code.
- Discord's own search is the nearest thing that Staff already know: buttons for "from a user", "in a channel", "before a date", with `from:` and `in:` as [shortcuts](https://support.discord.com/hc/en-us/articles/115000468588-How-to-Use-Search-on-Discord). On phones, the filters are offered as a list to tap.

Two details that prevent frustration:

- **Text that is not a valid query should still search.** Seq does this: when an expression is not valid, it [searches for the text as typed](https://datalust.co/docs/the-seq-query-language). Dozzle keeps the last valid expression and shows a [warning](https://github.com/amir20/dozzle/blob/v11.6.7/assets/composable/logs/search.ts).
- **Codes and ids are pasted, not typed.** Our reading: an error code or a Ticket id pasted in the plain box should find its event without any prefix.

If a search is part of an address, it can end up in the proxy's own log: nginx's standard format records the [full request line](https://nginx.org/en/docs/http/ngx_http_log_module.html). This is true for the stream too, because `EventSource` only accepts an address, with no body and no custom headers ([specification](https://html.spec.whatwg.org/multipage/server-sent-events.html#the-eventsource-interface)).

## 3. Streaming

### Reverse proxies

- **nginx** passed each event at once with the settings in Rustmail's documentation, in versions 1.28.3 and 1.30.9, although [`proxy_buffering`](https://nginx.org/en/docs/http/ngx_http_proxy_module.html#proxy_buffering) is on by default **[run]**. Dozzle still reports [pages that hang behind nginx](https://dozzle.dev/guide/faq) and advises turning buffering off.
- **nginx with `gzip_types *`** held every event until the stream ended. The response header `X-Accel-Buffering: no` fixed it, with no change to the proxy's settings **[run]**. Dozzle sends this header. axum does not add it by itself.
- **nginx cuts a silent stream at 60 s** ([`proxy_read_timeout`](https://nginx.org/en/docs/http/ngx_http_proxy_module.html#proxy_read_timeout)). Ours was closed at 60.0 s, and it survived with a comment line every 15 s **[run]**. The [specification](https://html.spec.whatwg.org/multipage/server-sent-events.html#authoring-notes) advises the same interval. axum has [`KeepAlive`](https://docs.rs/axum/0.8.9/axum/response/sse/struct.KeepAlive.html), 15 s by default, but it must be turned on.
- **Caddy 2.11.9 and Traefik 3.8.3** passed each event at once, with and without their own compression, and kept a stream that was silent for 75 s **[run]**. Dozzle reports that Traefik's compression [broke its streams](https://dozzle.dev/guide/faq) in some installations; we could not reproduce it.
- **Cloudflare** ends a request with [error 524](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-5xx-errors/error-524/) after about two minutes without data. Its tunnels hold responses back [unless the type is `text/event-stream`](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/troubleshoot-tunnels/common-errors/).
- **WebSocket** is where users need help. Uptime Kuma has a [whole page](https://github.com/louislam/uptime-kuma/wiki/Reverse-Proxy) of proxy settings that begins by saying that, unlike other web apps, it needs two more headers.
- A new standard header, [`Incremental: ?1`](https://www.rfc-editor.org/rfc/rfc10036.html), asks proxies not to hold a response back. It is from August 2026; most proxies don't know it yet and ignore it.

### Compression

Rustmail compresses the API's answers with [`tower-http`](https://docs.rs/tower-http/0.7.1/tower_http/compression/predicate/struct.DefaultPredicate.html), whose default rule leaves out `text/event-stream`.

| Stream, through Rustmail's compression layer **[run]** | Events arrive |
|---|---|
| Server-sent events, default rule | One by one |
| Server-sent events, compression forced, `async-compression` 0.4.33 (locked today) | All at the end |
| Other stream (lines of JSON), default rule, 0.4.33 and 0.4.39 | All at the end |
| The same, 0.4.40 and 0.4.59 | One by one |
| The same, browser that doesn't accept compression | One by one |
| WebSocket | One by one |

So a streamed `fetch`, as in Home Assistant's raw log, needs either an update of `async-compression` to 0.4.40 or later ([changelog](https://github.com/Nullus157/async-compression/blob/main/crates/async-compression/CHANGELOG.md)) or an exception in the rule. The same goes for a long export sent as a stream.

### Session cookies

- The browser sends the session cookie with `EventSource` on the same site, with no code **[run]**.
- `EventSource` can't add headers, so an API key in a header doesn't work with it.
- It [doesn't say why it failed](https://html.spec.whatwg.org/multipage/server-sent-events.html#the-eventsource-interface). A 401 (session ended) and a 502 (Rustmail restarting) look the same **[run]**. Dozzle asks the server separately whether the session is [still valid](https://github.com/amir20/dozzle/blob/v11.6.7/assets/composable/ui/sseReconnect.ts).
- A stream can outlive the session that opened it. A viewer whose session ends, or who loses the permission, keeps receiving events until the server closes the stream. The server can check again at intervals, or give each stream a maximum life and let the page reconnect.
- Pterodactyl solves it for WebSocket with a [token valid for 10 minutes](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Controllers/Api/Client/Servers/WebsocketController.php), renewed while the console is open.

### Reconnecting without missing or repeating an event

What the browser does by itself, the same in Chromium and Firefox **[run]**:

| What happens | What `EventSource` does |
|---|---|
| The stream ends | Reconnects, sends the last id received, obeys the `retry` delay |
| 401, 502 or another error, or a wrong content type | Closes. Never tries again |
| 204 | [Closes](https://html.spec.whatwg.org/multipage/server-sent-events.html): this is how a server says "stop" |

What the page and the server have to add:

1. **An id that always increases**, sent as the event's `id`. A time is not enough: two events can share it.
2. **A replay.** On connection, the server sends the stored events after the last id, then the new ones. Our reading, not run: start listening for new events *before* reading the stored ones, and drop the ids already sent. In the other order, an event written between the two steps is lost.
3. **The last id in the address when the page opens a new connection.** A new `EventSource` starts with an [empty last id](https://html.spec.whatwg.org/multipage/server-sent-events.html#the-eventsource-interface), so the built-in header doesn't help there.
4. **A growing, slightly random delay between attempts.** [Dozzle](https://github.com/amir20/dozzle/blob/v11.6.7/assets/composable/ui/sseReconnect.ts) and [Pterodactyl](https://github.com/pterodactyl/panel/blob/v2.0.0/resources/scripts/plugins/Websocket.ts) both go from 1 to 30 s. Dozzle also tries again when the tab becomes visible or the network comes back.
5. **A visible gap.** Events can be missing because they were deleted, or because one viewer was too slow. Tokio's [`broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html#lagging) channel never waits for a slow reader: it drops the oldest messages for that reader and reports how many. That suits the rule that logging never blocks the bot. Grafana Loki also [reports dropped entries](https://grafana.com/docs/loki/latest/reference/loki-http-api/#stream-logs) to the page.
6. **A visible state**: live, paused, reconnecting, disconnected.

`gloo-net`'s `EventSource` [says nothing while the browser reconnects](https://docs.rs/gloo-net/0.8.0/gloo_net/eventsource/futures/); it reports an error only when the connection is closed for good.

### Open connections

- **Shutdown.** With one stream open, axum's graceful shutdown did not finish until the viewer left **[run]**. Streams have to end when Rustmail stops.
- **Tabs.** Over plain HTTP, a browser opens 6 connections per site. With 6 streams open, an ordinary request to the same site waited until a stream closed **[run]**. Behind a proxy with HTTP/2 the limit is [about 100](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events). Closing the stream in hidden tabs, or sharing one stream for the whole panel, avoids it.
- **Viewers that disappear.** A sleeping laptop doesn't close its connection. Dozzle gives each write [10 seconds](https://github.com/amir20/dozzle/blob/v11.6.7/internal/web/sse/sse.go) before it drops the viewer.

## 4. Long lists in Yew

### Cost

Time for the first draw, then average time to add 20 rows, in milliseconds **[run]**. Yew 0.23 in release mode; one row in seven wraps onto several lines. 33 ms is the smallest delay the test can measure. The numbers compare the methods; they are not a promise for other computers.

| Method | 1,000 rows, Chromium | 1,000 rows, Firefox | 5,000 rows, Chromium | 5,000 rows, Firefox | 20,000 rows, Chromium | 20,000 rows, Firefox |
|---|---|---|---|---|---|---|
| All rows, each with a key | 126 / 94 | 91 / 121 | 448 / 433 | 378 / 371 | 1753 / 1743 | 1019 / 2040 |
| Same, `content-visibility: auto` on each row | 42 / 62 | 42 / 99 | 201 / 232 | 190 / 367 | 849 / 1059 | 741 / 2257 |
| Blocks of 100 rows | 120 / 34 | 69 / 32 | 438 / 33 | 231 / 43 | 2012 / 46 | 989 / 155 |
| Blocks of 100 rows, `content-visibility: auto` on each block | 25 / 33 | 42 / 33 | 87 / 33 | 125 / 45 | 359 / 33 | 594 / 33 |
| Only the visible rows (40) | 20 / 33 | 19 / 33 | 18 / 33 | 17 / 33 | 14 / 33 | 11 / 33 |

- Yew compares every row at each update. CSS can't remove that cost. A block is a component whose properties don't change, so Yew skips it.
- The simplest limit is the number of rows. Dozzle keeps 400, and Rustmail's other lists show at most 200 per page. At 1,000 rows, even the plain list took about 0.1 s per update.

### Only the visible rows, or all of them?

| | Only the visible rows | All rows, in blocks with `content-visibility` |
|---|---|---|
| Cost | The same at any length | Grows slowly |
| The browser's own search (Ctrl+F) | Finds only the rows drawn | [Works](https://drafts.csswg.org/css-contain-2/#content-visibility) |
| Selecting and copying many lines | Only the rows drawn | Works |
| Screen readers | Only the rows drawn; needs extra attributes | [Rows stay available](https://developer.mozilla.org/en-US/docs/Web/CSS/content-visibility#accessibility) |
| Rows of different heights | Must be measured or estimated | The browser does it |
| Support | Everywhere | Chrome 85, Firefox 125, Safari 26 ([MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/content-visibility#browser_compatibility)); older browsers ignore it and draw everything |

### Rows of different heights

- **Avoid the problem**: one line per event, cut at the end, with the full text in a detail panel. Every row then has the same height.
- **Measure**: draw the row, read its height, correct the position. [`yew-virtual`](https://crates.io/crates/yew-virtual) does this.
- **Calculate**: Grafana [measures the text](https://github.com/grafana/grafana/blob/v13.4.1/public/app/features/logs/components/panel/virtualization.ts) before drawing. This is the most code.

Ready-made crates for Yew:

| Crate | State |
|---|---|
| [`yew-virtual` 0.2.0](https://crates.io/crates/yew-virtual) | April 2026, Yew 0.23, different heights, MIT. Compiles with Yew 0.23 **[run]**. Very few users (61 downloads). In its [source](https://docs.rs/crate/yew-virtual/0.2.0/source/src/hooks/item_measurement_registry.rs), one function per measured row stays in memory until the list is closed |
| [`yew-virtualized` 0.2.0](https://crates.io/crates/yew-virtualized) | March 2023, needs Yew 0.20 |
| [`yew-virtual-scroller` 0.1.0](https://crates.io/crates/yew-virtual-scroller) | 2020, needs Yew 0.17, one height only |
| [`yew-infinite-for` 0.1.3](https://crates.io/crates/yew-infinite-for) | 2022, needs Yew 0.19 |

### Keeping the position while events arrive

Browsers have [scroll anchoring](https://developer.mozilla.org/en-US/docs/Web/CSS/overflow-anchor/Guide_to_scroll_anchoring): when something is added above, they move the scroll so that the text being read stays in place. Chrome and Firefox have had it for years. Safari has it [only since version 27](https://developer.mozilla.org/en-US/docs/Web/CSS/overflow-anchor#browser_compatibility), so iPhones that are not up to date don't.

| The reader has scrolled into the list, then **[run]** | Chromium | Firefox |
|---|---|---|
| 100 rows added above or below | Did not move | Did not move |
| 100 rows removed at the top | Did not move | Did not move |
| Rows added above and below, then 50 removed at the top, plain rows | Did not move | **Jumped by 1,730 pixels**, two runs out of two |
| The same, in blocks with `content-visibility` | Did not move | Did not move |

- **Exactly at the top, scroll anchoring is off**, [by specification](https://www.w3.org/TR/css-scroll-anchoring-1/#suppression-triggers). In a newest-first list, a reader at the top sees new events arrive, and a reader 10 pixels lower keeps their place **[run]**. This is the "follow or pause" behaviour with no code.
- An oldest-first list does not follow by itself. The page must scroll to the end after each update, only if the reader was already there.
- Our reading: the safest rule is to remove nothing while the reader is away from the newest event, and to show "N new events" instead. Dozzle works this way.

## 5. Accessibility

| Subject | Fact |
|---|---|
| Levels | Colour must not be [the only sign](https://www.w3.org/TR/WCAG22/#use-of-color). Home Assistant gives critical, error and warning [three different icons](https://github.com/home-assistant/frontend/blob/20261125.7/src/panels/config/logs/util.ts), plus text. In Sonarr, info, debug and trace share one icon. Dozzle shows a [coloured dot](https://github.com/amir20/dozzle/blob/v11.6.7/assets/components/logs/entries/LogLevel.vue) with no text, and a longer bar for errors, so the other levels differ only by colour |
| Contrast | Text needs [4.5 to 1](https://www.w3.org/TR/WCAG22/#contrast-minimum), icons [3 to 1](https://www.w3.org/TR/WCAG22/#non-text-contrast), in the light and dark themes |
| Pause | Content that updates by itself next to other content needs a way to [pause, stop or hide it](https://www.w3.org/TR/WCAG22/#pause-stop-hide), with no five-second tolerance. Our reading: a pause that exists only by scrolling is hard to discover, and a button is the clear answer |
| Keyboard | Everything must [work without a mouse](https://www.w3.org/TR/WCAG22/#keyboard): scrolling the list, opening an event, returning to the newest. Shortcuts made of a single letter must be [possible to turn off or change](https://www.w3.org/TR/WCAG22/#character-key-shortcuts), or work only when the list has the focus |
| Selecting text | Grafana's rows are not `<button>` elements, because Safari then [prevents selecting text](https://github.com/grafana/grafana/blob/v13.4.1/public/app/features/logs/components/panel/LogLine.tsx). A separate button in the row avoids the conflict |
| Movement | Grafana's highlight on new lines respects the ["reduced motion"](https://github.com/grafana/grafana/blob/v13.4.1/public/app/features/explore/Logs/LiveLogs.tsx) setting |

### Screen readers and live events

- The [`log` role](https://www.w3.org/TR/wai-aria-1.2/#log) reads new entries aloud when the reader is idle. Its definition says that entries are added "only to the end of the log", so it doesn't fit a newest-first list. It needs [a name](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/log_role).
- Our reading: reading every event aloud on a busy bot would make the page unusable. WCAG's own explanation warns against making a page [too "chatty"](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html).
- Short messages such as "18 results returned" must [reach screen readers](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html) without moving the focus. "12 new events", "Paused" and "Connection lost" are of the same kind.
- The [`feed` pattern](https://www.w3.org/WAI/ARIA/apg/patterns/feed/) is made for lists that load more while reading: Page Up and Page Down move from entry to entry, and each entry gives its position. It is an alternative to a table, and it means more code.
- A plain `<table>` gives column names for free. If its rows are stacked with CSS on phones, the column names have to be added back to each cell.

## How the checks were run

- **Server**: a small axum 0.8.9 server with tower-http 0.7.1 and the versions locked by Rustmail, sending 5 events one second apart. It was read by a simple client that noted when each part arrived.
- **Proxies**: nginx 1.28.3 and 1.30.9, Caddy 2.11.9 and Traefik 3.8.3 in containers, in front of that server. nginx used the proxy settings from Rustmail's documentation, over HTTP/1.1 without TLS.
- **Browsers**: Chromium 159 and Firefox 162 on a desktop computer, without a visible window.
- **Lists**: a Yew 0.23 page in release mode, in the same two browsers, with a list 600 pixels high. Each case was run once, while the computer was also doing other work.

## Not verified

- Safari, and any browser on a real phone: speed, scroll position, and what happens to a stream when the screen turns off.
- Real screen readers. The accessibility section comes from the specifications.
- Nginx Proxy Manager, Cloudflare and HTTP/2 were read about, not run. WebSocket was run without a proxy only.
- The hanging streams that Dozzle reports behind nginx and Traefik: not reproduced, so the cause is unknown.
- `yew-virtual` compiles, but it was not used in a page.
- Why Firefox jumped in one of the sequences.
- The replay method (listen first, then read the stored events) is reasoning. It was not built.
- No research was found on how people who don't write code search in logs.
