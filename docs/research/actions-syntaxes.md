# Which syntaxes can fill a request and read a response without scripting

Checked on 2026-12-31.

"Tested" means a small program written for this ticket, with the crate versions listed under "Rust crates".

## What this means for the design

- **Inserting text into a JSON body is unsafe, even when the result parses.** A value containing a quote added an `"admin": true` field in a test. Replacing values inside an already parsed document can't do that. *How a request is built; Does the whole design hold against its threats.*
- **Percent-encoding doesn't protect a URL path.** The URL Standard treats `%2e%2e` like `..`, so a value of `..` changes which endpoint is called. Such values have to be refused. *How a request is built; Does the whole design hold against its threats.*
- **Console lines have no common escaping rule.** Each game splits and reads a line its own way, so only a list of allowed characters is safe in general. *How Actions work over RCON and WebSocket; What an Action can ask Staff for.*
- **No general template engine checked here is free of loops by default.** Only Liquid without its standard library, or a plain placeholder syntax, refuses loops and conditions when the template is parsed. *How a request is built; What a result shows, and to whom; Where the shared Run code lives.*
- **JSON Pointer reads one value and can't read a list.** A list needs either a second, relative path for each item, or a syntax with a wildcard. *How a response is read; How choices served by the External system work.*
- **JMESPath returns `null` both for a missing field and for a field set to `null`.** JSON Pointer and JSONPath keep them apart. *How a response is read.*
- **Both JSONPath crates have an open bug where a short path blocks a CPU core.** This matters most for imported files, because the person who wrote the path isn't the admin. *How definitions are exported and imported; Does the whole design hold against its threats; Where the shared Run code lives.*
- **Every path crate, and every template crate measured below, runs in WASM**, so the panel can validate and preview with the server's code. Full JSONPath adds about 300 KB compressed; JSON Pointer adds nothing. *Where the shared Run code lives; How the Connection and Action editors look and behave.*
- **Comparable tools let people pick a field from a real test response** instead of typing a path. The path syntax is then mostly hidden. *How the Connection and Action editors look and behave; How an admin tests an Action.*
- **Guessing a value's type from its text causes surprises**, which Home Assistant documents. Declared types avoid this. *How a request is built; What an Action can ask Staff for.*

## Templates

### Which syntaxes stay free of loops and conditions

| Option | Loops and conditions | Missing variable | Escaping |
|---|---|---|---|
| Plain placeholder, own code | None | Own choice | Own code, by position |
| [`leon`](https://docs.rs/leon/3.0.5/leon/), `{name}` | None: "it supports no logic, only replaces" | Error, or a default | None, values are inserted as they are |
| [Liquid without `stdlib`](https://docs.rs/liquid/0.26.11/liquid/struct.ParserBuilder.html), `{{ a.b[0] }}` | `for`, `if` and filters refused at parsing (tested) | Error (tested) | None built in |
| [minijinja](https://docs.rs/minijinja/3.1.0/minijinja/), `{{ a.b }}` | `for`, `if`, `set` and `with` [have no feature flag](https://docs.rs/minijinja/3.1.0/src/minijinja/compiler/parser.rs.html), so they stay with every feature off (tested) | Empty text by default, error in strict mode | HTML, JSON, or a custom formatter |
| [Handlebars](https://docs.rs/handlebars/6.4.4/handlebars/), [upon](https://docs.rs/upon/0.11.0/upon/syntax/index.html), Tera | Part of the language | Varies | A function or formatter set in code |
| [URI Template, RFC 6570](https://www.rfc-editor.org/rfc/rfc6570.html) | None | Skipped | Built in, for URLs only |

- minijinja only lets you remove multi-template tags, macros and loop controls. Reading its syntax tree, to refuse a loop, needs `unstable_machinery`, which has [no semver guarantee](https://docs.rs/minijinja/3.1.0/minijinja/).
- Its [`fuel` setting](https://docs.rs/minijinja/3.1.0/minijinja/struct.Environment.html) limits the time and memory of one render. A double loop of 81 million steps took 4.7 s without it, and stopped after 1 ms with 50,000 units (tested).
- minijinja can also evaluate a single expression such as `number < 42`. That could serve display conditions, but its documentation calls this "a minimal scripting language". *How lookups come before the main request, and what conditions can show.*

**Values must not be read as templates again.** BotGhost, a Discord bot builder, has a ["Sanitize response data"](https://botghost.com/docs/custom-commands-and-events/actions/api-actions/send-an-api-request) option so that a response containing `{user_id}` isn't resolved later. Rendering in a single pass avoids the problem; calling `replace` once per variable doesn't, because later calls also search the values already inserted.

**Syntaxes already used in Rustmail.** Translations use `{name}`, and `{{key}}` inserts a Snippet in `!reply`. Reusing `{{...}}` for Actions would give it two meanings.

### Escaping by position

| Position | Rule | What was seen in tests |
|---|---|---|
| URL path | Encode everything except [unreserved characters](https://www.rfc-editor.org/rfc/rfc6570.html#section-3.2.2). Refuse empty values, `.` and `..`, because [`%2e%2e` counts as `..`](https://url.spec.whatwg.org/#double-dot-path-segment) | In `/v1/players/{id}/ban`, an encoded `..` gives `/v1/ban`. [`path_segments_mut`](https://docs.rs/url/2.5.9/url/struct.PathSegmentsMut.html) ignores the value instead, giving `/v1/players/ban` |
| Query and form | [`application/x-www-form-urlencoded`](https://url.spec.whatwg.org/#urlencoded-serializing) | `a&b=c d` becomes `a%26b%3Dc+d` |
| Header | [CR, LF and NUL are "invalid and dangerous"](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.5): refuse them | [`HeaderValue::from_str`](https://docs.rs/http/1.4.0/http/header/struct.HeaderValue.html) refuses them, and also refuses `é`. `from_bytes` accepts `é` |
| JSON string | Escape [quotes, backslashes and control characters](https://www.rfc-editor.org/rfc/rfc8259.html#section-7) | See the next section |
| GraphQL | Keep the query fixed and send values in `variables`: ["we should never be doing string interpolation"](https://graphql.org/learn/queries/#variables) | Not tested |
| Console line | No standard | See below |

A URL holds two positions, path and query, with different rules. An engine with one escape function per template therefore has to render each part separately.

**Console lines.**
- In Valve's published Source SDK, a command ends at `;` outside quotes, and [at a line break even inside quotes](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/tier1/commandbuffer.cpp).
- In Minecraft, [`@a` and `@e`](https://minecraft.wiki/w/Target_selectors) select all players or all entities. Two characters are enough to target everyone.
- So quoting isn't enough: what is allowed depends on what the value is meant to be, such as a player name, an identifier or a number.

### Inserting a value in a JSON body

| Approach | Example | For | Against |
|---|---|---|---|
| A. Insert text, then send | `{"reason": "{{reason}}"}` | Easy to explain. [Home Assistant's own example](https://www.home-assistant.io/integrations/rest_command/) does this | A quote in the value can add fields, and a line break makes the body invalid (both tested) |
| B. Insert each value already encoded as JSON | `{"reason": {{reason}}}` | Safe, and keeps types. Exists as [minijinja's JSON mode](https://docs.rs/minijinja/3.1.0/minijinja/enum.AutoEscape.html) and Home Assistant's [`to_json`](https://www.home-assistant.io/template-functions/to_json/) | The template isn't valid JSON, so it can't be checked as JSON when saved. Quotes added out of habit break it. Text around a value isn't possible. A `safe` filter, if enabled, turns the protection off (tested) |
| C. Parse the body first, then replace inside its text values | `{"reason": "{{reason}}", "amount": "{{amount}}"}` | The template is valid JSON and can be checked when saved. A value can never add a field (tested) | Needs a rule for types, see below |
| D. A table of fields, with no JSON shown | `reason` → value, type | Nothing to escape or to get wrong | Nested lists are hard to express |

Approach C is in use elsewhere:
- BotGhost's ["Safely insert variables into a JSON body"](https://botghost.com/docs/custom-commands-and-events/actions/api-actions/send-an-api-request): the bot "reads the JSON first, then fills in variables inside the text values".
- The [Amazon States Language](https://states-language.net/spec.html) marks a replaced value in the field's name: `"total.$": "$.transaction.total"`.
- [Zendesk's integration platform](https://developer.zendesk.com/documentation/integration-services/developer-guide/zis-custom-actions/) uses the same marker, plus `{{$.path}}` inside a text. It doesn't allow placeholders in field names.

C and D can share one stored form, since a field table is a flat JSON object.

What C has to settle (*How a request is built*):
- **Types.** A common rule is that a placeholder alone in its text keeps the type of its value, and that a placeholder with text around it gives text. The type then comes from the variable, so an identifier has to be declared as text.
- **Large identifiers.** Integers above 2^53 − 1 [should be sent as text](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.2), because many receivers can't hold them exactly. Discord identifiers are above that limit.
- **Empty optional values.** Leaving the field out, sending `null` and sending `""` are three different requests. BotGhost has an option to leave empty fields out. Zapier sends people to its [raw request mode](https://help.zapier.com/hc/en-us/articles/8496326446989-Send-webhooks-in-Zaps) to send empty values.
- **Formatting.** The body is written again, so fields come out in alphabetical order unless serde_json's `preserve_order` feature is on, and `10.10` becomes `10.1` (tested). A signature has to be computed on the final bytes.

## Response paths

| | JSON Pointer | JSONPath | JMESPath | Dot path |
|---|---|---|---|---|
| Example | `/data/list/0/name` | `$.data.list[*].name` | `data.list[].{label: name, value: id}` | `data.list.0.name` |
| Defined by | [RFC 6901](https://www.rfc-editor.org/rfc/rfc6901.html) | [RFC 9535](https://www.rfc-editor.org/rfc/rfc9535.html) | [jmespath.org](https://jmespath.org/specification.html), with a compliance suite | Each tool |
| Result | One value | A list of zero or more values | One value, which can be a new structure | One value |
| Lists | One index only | Wildcard, slices | Wildcard, slices, renamed fields | One index only |
| Conditions | None | Filters, regular expressions | Filters, comparisons, functions | None |
| Missing field | Error, which the application [should define](https://www.rfc-editor.org/rfc/rfc6901.html#section-7) | Empty list | `null` | Each tool |
| Field set to `null` | `null` | A list holding `null` | `null` | Each tool |

- **JSON Pointer** needs `~1` for a `/` in a field name and `~0` for a `~`. In serde_json, a path without its leading `/` returns "nothing", exactly like a missing field, so a typing mistake stays hidden. [`jsonptr`](https://docs.rs/jsonptr/0.8.2/jsonptr/) reports the two cases separately, with a position (tested).
- **JSONPath** has a named subset, the [singular query](https://www.rfc-editor.org/rfc/rfc9535.html#section-2.3.5.1): only names and indexes, so at most one result. The RFC also requires that errors in the path itself never depend on the data, so a path can be fully checked when it is saved.
- **JMESPath** is the only one that can turn a list into label and value pairs in one expression. It does so with a larger language, including the filters and functions Actions are meant to avoid.
- **Dot paths** are the easiest to read, but field names containing the separator are ambiguous. Zapier documents this problem for its own [`__` separator](https://help.zapier.com/hc/en-us/articles/8496343026701-Send-data-between-steps-by-mapping-fields).

**Options for lists** (*How a response is read; How choices served by the External system work*):
1. One path to the list, then one relative path per field of an item. This works with JSON Pointer or dot paths, and guarantees that label and value come from the same item.
2. A singular query plus a single `[*]`: a small subset of RFC 9535 that can be parsed without a full engine.
3. Two full JSONPath queries, one for labels and one for values. If one item lacks a name, the two lists no longer line up.
4. A JMESPath expression that builds the pairs.

**What parsing already changes in a response** (tested with serde_json):
- More than 127 nested levels are refused, [by default](https://docs.rs/serde_json/1.0.158/src/serde_json/de.rs.html).
- For a repeated field name, the last value wins.
- Integers above the 64-bit limit lose digits, and `10.10` is shown as `10.1`. Amounts need a declared format, or serde_json's `arbitrary_precision` feature, which Cargo then [turns on for every crate in the build](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification).

## How comparable tools show this

| Tool | Filling a request | Reading a response |
|---|---|---|
| [n8n](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.httprequest/) | Each part offers "Using Fields Below" or "Using JSON" | [Dragging a field](https://docs.n8n.io/build/work-with-data/reference-data/use-the-ui-mapper) from the previous result writes the expression |
| [Zapier](https://help.zapier.com/hc/en-us/articles/8496326446989-Send-webhooks-in-Zaps) | Key and value rows, `item__price` for nested fields. Raw JSON is a separate mode, "much less forgiving" | [A menu of fields](https://help.zapier.com/hc/en-us/articles/8496343026701-Send-data-between-steps-by-mapping-fields) taken from test data, shown as colored pills, with a tree view that gives each type |
| [BotGhost](https://botghost.com/docs/custom-commands-and-events/actions/api-actions/send-an-api-request) | Key and value rows, or raw JSON. Secrets are inserted by name, as `{SECRET_NAME}` | Clicking a value in the test response copies its variable, `{name.response.age}` |
| [Intercom](https://www.intercom.com/help/en/articles/6298282-how-to-set-up-data-connectors-for-workflows-and-inbox) | Attributes inserted in the URL and body | Fields are mapped after a test request. A warning says that the test really runs, including a `DELETE` |
| [Home Assistant](https://www.home-assistant.io/integrations/rest_command/) | A text template for the URL and body | Status, content and headers, read in templates |

What they share (*How the Connection and Action editors look and behave; How an admin tests an Action*):
- A simple mode with rows, and a raw mode for the rest.
- Fields come from a real test response. Zapier tells people to run the test again when a field is missing.
- Testing a request that changes something really changes it. BotGhost lets people [edit the test values](https://botghost.com/docs/custom-commands-and-events/actions/api-actions/send-an-api-request) first, but still sends the request.

Two documented difficulties:
- n8n lists ["JSON parameter need to be an valid JSON"](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.httprequest/common-issues) among its common issues.
- Home Assistant [converts a result to the type it looks like](https://www.home-assistant.io/docs/templating/types/): `42` becomes a number, `01234` stays text, and `22, 54` becomes a pair of numbers.

## Rust crates

All of these compile to `wasm32-unknown-unknown`. The ones with a size were also run there, in Node.js without wasm-bindgen. Sizes are for a minimal optimized module after gzip. The first line is the baseline, which includes parsing JSON.

| Crate | Latest release | Size | Hostile input |
|---|---|---|---|
| serde_json `pointer` | 1.0.158, 2026-12 | 28 KB | No recursion: the path is split at each `/` |
| jsonptr | 0.8.2, 2026-08 | 28 KB | Not tested |
| leon | 3.0.5, 2026-12 | 31 KB | Not tested |
| jmespath | [0.5.0, 2026-01](https://crates.io/crates/jmespath) | 64 KB | No depth limit: 20,000 nested parentheses abort the process (tested) |
| serde_json_path | 0.7.2, 2025-02 | 321 KB, or 53 KB without functions and regular expressions | [Exponential parsing time](https://github.com/hiltontj/serde_json_path/issues/128) with nested filters, and [an abort](https://github.com/hiltontj/serde_json_path/issues/129) with deep nesting. Both open, both reproduced |
| jsonpath-rust | 1.0.13, 2026-11 | 367 KB | [Limits nesting to 128](https://docs.rs/jsonpath-rust/1.0.13/src/jsonpath_rust/parser.rs.html), but [unclosed function calls](https://github.com/besok/jsonpath-rust/issues/129) take exponential time. Open, reproduced |
| liquid, no `stdlib` | 0.26.11, 2025-02 | 107 KB | Not tested |
| minijinja, no defaults | 3.1.0, 2026-11 | 134 KB | Parser depth limited to 150, `fuel` for rendering |
| handlebars | 6.4.4, 2026-08 | 97 KB | 20,000 nested blocks abort the process (tested) |
| tera, upon | 2.4.0, 2026-09; 0.11.0, 2026-07 | Compiled only | Not tested |

- **An abort can't be caught.** A stack overflow stops the whole process, so one bad path would stop the bot. In WASM, it stops the panel's code with an error, and it happens earlier: between 1,000 and 2,000 levels for serde_json_path, and between 2,000 and 5,000 for jmespath (tested).
- **A length limit doesn't fix the exponential cases.** For serde_json_path, the issue reports 36 s for a path of 74 characters. Refusing filters before parsing, or using a subset without them, does.
- **Results can also grow.** `[*,*]` repeated 24 times returned 16.7 million values from a document with one value (tested). Real wildcards are limited by the size of the response.
- **Conformance.** On the [official JSONPath test suite](https://github.com/jsonpath-standard/jsonpath-compliance-test-suite) (753 cases), serde_json_path passed 745 and jsonpath-rust 735. All the failures of the first and 16 of the 18 of the second are in filters and their functions.
- **Sharing code.** The bot and the panel already depend on serde_json; the shared types crate doesn't yet. JSON Pointer or an own subset would add no other dependency.

## Not verified

- **Zendesk's action builder for support teams**: its help pages refuse automated reading. Only the developer platform is described here. To check: open "Creating custom actions" on support.zendesk.com in a browser.
- **How Source servers split a line received over RCON**: Valve's wiki couldn't be read, and the SDK file shows the general command buffer only. To check: test on a real server, in the RCON ticket.
- **Whether servers decode `%2F` in a path before routing**: this depends on each server. To check: send an encoded `/` to a few common frameworks.
- **jsonptr, leon, liquid, tera and upon with hostile input**: to check, repeat the nesting tests on the one that is chosen.
- **The real size added to the panel**: the sizes above are for separate modules. To check: build the panel with and without the crate.
- **How these screens look today**: tool descriptions come from their documentation, not from using them. The Zapier pages cover its "Classic Zaps".
