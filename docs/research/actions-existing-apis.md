# How existing HTTP APIs authenticate, answer and fail

Checked on 2026-12-31.

Ten APIs, read from their documentation or source: Tebex Plugin API, Shopify Admin (GraphQL), WooCommerce REST, Stripe v1, PayPal REST, Palworld, Pterodactyl 2.0.0, a FiveM resource using `SET_HTTP_HANDLER`, WHMCS (self-hosted billing) and n8n's Webhook node (self-hosted workflow tool). The first five are shops and payment providers. With FiveM and n8n, the server owner writes the endpoint, so they need little from Rustmail.

## What this means for the design

- **Eight of the ten need a lookup** before at least one ordinary action, and four of those can need two in a row. Without chained lookups, a refund or a suspension means Staff paste an id by hand. *How lookups come before the main request, and what conditions can show.*
- **None of the eight fixed APIs can be searched by Discord id by default.** Three can if the owner stored it there first (Shopify, Stripe, Pterodactyl). For the other five, Staff must give an email, a player name or an order number, or pick from a list. *How lookups come before the main request, and what conditions can show; What an Action can ask Staff for; How choices served by the External system work.*
- **A 2xx status isn't always a success.** Shopify and WHMCS report errors in the body, and n8n can answer 200 when the workflow did nothing. An Action needs a success rule that can read the body. *How a response is read.*
- **Two of the ten need a token that Rustmail fetches and renews**, and they differ in how the client authenticates and which header carries the token. Shopify no longer lets owners create apps with a permanent token. *What a Connection holds; How Secrets are stored, replaced and kept hidden.*
- **Only three offer idempotency keys**: two in headers with different names, and Shopify inside the GraphQL text, where refunds require one. For the other seven, a repeated request can repeat the effect. *How a request is built; Which limits and confirmations apply to a Run; What happens when a Run goes wrong.*
- **Six can accept a request before its effect is finished**, so "accepted" and "done" are different results. *How late results come back; What a result shows, and to whom.*
- **None of the five shop and payment services documents a way to add a header to its webhooks.** Rustmail's external API expects `X-API-Key` and its own body format. Something must stand in between, or Rustmail must accept other formats. *What an External system can send to Rustmail on its own.*
- **Test and production differ in three ways**: another host (PayPal), another key on the same host (Stripe), another path (n8n). *What a Connection holds; How an admin tests an Action.*

## Capabilities: how common, and what breaks without them

"Needed by" counts the APIs that can't do ordinary work without it. FiveM and n8n are counted only where their own behaviour requires it.

| Capability | Needed by | Which | What breaks without it |
|---|---|---|---|
| Read a value inside nested objects and lists | 8 | All but FiveM, n8n | No id for the next request, no useful result |
| At least one lookup before the effect | 8 | All but FiveM, n8n | Staff find and paste ids themselves |
| Never retry automatically | 7 | All but Shopify, Stripe, PayPal | A timeout can cause a double payment or credit |
| JSON body | 6 | Tebex, Shopify, WooCommerce, PayPal, Palworld, Pterodactyl | Most APIs are unusable |
| Choose where the error message is | 6 | Tebex, Shopify, WooCommerce, Stripe, PayPal, Pterodactyl | Staff see only a status code |
| "Accepted" as a result of its own | 6 | Tebex, Stripe, PayPal, Palworld, Pterodactyl, n8n | Rustmail says "done" too early |
| Convert dates that aren't ISO 8601 with an offset | 5 | Tebex, WooCommerce, Stripe, Palworld, WHMCS | Wrong or unreadable times |
| Two lookups in a row | 4 | Shopify, WooCommerce, Stripe, WHMCS | Refunds and suspensions start from a pasted id |
| Idempotency key | 3 | Shopify, Stripe, PayPal | Shopify refunds are refused, the others can't be retried safely |
| Success without a body, or without a documented one | 3 | Tebex, Pterodactyl, Palworld | A successful Run looks like an invalid response |
| Success rule that reads the body | 3 | Shopify, WHMCS, n8n | Failures are shown as successes |
| Secret in a header the admin names | 2 | Tebex, Shopify | Can't log in |
| Bearer token | 2 | PayPal, Pterodactyl | Can't log in |
| HTTP Basic | 2 | WooCommerce, Palworld | Can't log in. PayPal's token request needs it too |
| Token fetched and renewed (client credentials) | 2 | Shopify, PayPal | Access stops within hours |
| Form-encoded body | 2 | Stripe, WHMCS | Unusable. Both token requests need it too |
| Filter a returned list | 2 | PayPal, Palworld | Staff pick from the full list |
| Secret inside the body | 1 | WHMCS | Can't log in |
| GraphQL | 1 | Shopify | Works as JSON, but values must go in `variables` |
| Fixed extra headers | 1 | Pterodactyl (`Accept`) | Login errors come back as a redirect to an HTML page |
| Money in the smallest unit | 1 | Stripe | A refund 100 times too large or too small |
| Signed requests | 0 | WooCommerce, only over plain HTTP | HTTP-only stores don't work |
| Client certificate | 0 | None in the pages read | Nothing here |

## Authentication

| API | How | Notes |
|---|---|---|
| Tebex | `X-Tebex-Secret` header | [HTTPS only](https://docs.tebex.io/plugin/authentication) |
| Shopify | `X-Shopify-Access-Token` header | Token from [client credentials, valid 24 hours](https://shopify.dev/docs/apps/build/authentication-authorization/client-credentials-grant). Id and secret go [in the body](https://shopify.dev/docs/apps/build/authentication-authorization/access-tokens#client-credentials-grant) |
| WooCommerce | [Basic over HTTPS](https://woocommerce.github.io/woocommerce-rest-api-docs/#authentication-over-https), or keys in the query string | [OAuth 1.0a signature over plain HTTP](https://woocommerce.github.io/woocommerce-rest-api-docs/#authentication-over-http) |
| Stripe | [Basic with the key as username and no password, or Bearer](https://docs.stripe.com/api/authentication) | Keys can be restricted |
| PayPal | [Bearer token from client credentials](https://developer.paypal.com/api/rest/authentication/) | Id and secret go in a Basic header. `expires_in` was 31,668 seconds in the example |
| Palworld | [Basic](https://docs.palworldgame.com/api/rest-api/palwold-rest-api) | Its docs say to keep it on the LAN |
| Pterodactyl | [Bearer key](https://github.com/pterodactyl/panel/blob/v2.0.0/bootstrap/app.php) (Laravel Sanctum) | [Application keys are refused on the client API](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Middleware/Api/Client/RequireClientApiKey.php), where console commands are sent. [An administrator's account key works on both](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Requests/Api/Application/ApplicationApiRequest.php), with full rights |
| FiveM | [Nothing built in](https://github.com/citizenfx/fivem/blob/master/ext/native-decls/SetHttpHandler.md) | The script must check a header itself |
| WHMCS | [`identifier` and `secret` as body fields](https://developers.whmcs.com/api/authentication/) | [Restricted by IP address by default](https://developers.whmcs.com/api/access-control/) |
| n8n | [Basic, header, JWT, n8n login, or none](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook) | Optional IP allowlist |

- Shopify says of tools that ask owners to paste a token that they ["expect the older authentication flow"](https://shopify.dev/docs/apps/build/authentication-authorization/client-credentials-grant). Admin-created apps with a permanent token [can no longer be created](https://shopify.dev/docs/apps/build/authentication-authorization/access-tokens).
- A Pterodactyl setup with least privilege needs two keys, one for each API. If an Action has only one Connection, finding a server and then sending it a command needs the administrator's key.
- No API here requires a client certificate. n8n's own HTTP client [can send one](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.httprequest), which suggests that some APIs do.

## Request bodies

- **JSON**: Tebex, Shopify, WooCommerce, PayPal, Palworld, Pterodactyl.
- **Forms**: Stripe takes [form-encoded bodies and answers in JSON](https://docs.stripe.com/api), with nested keys such as [`metadata[order_id]`](https://docs.stripe.com/api/metadata). WHMCS sends every operation to [one address by POST](https://developers.whmcs.com/api/getting-started/), with the operation in an `action` field and `responsetype=json`.
- **GraphQL**: Shopify takes a [JSON POST to one address](https://shopify.dev/docs/api/admin-graphql).
- **Versions**: Shopify's address contains an API version, [supported for at least 12 months](https://shopify.dev/docs/api/usage/versioning). A saved Connection ages.
- **Test versions**: PayPal has [a separate sandbox host](https://developer.paypal.com/api/rest/requests/), Stripe [test keys on the same host](https://docs.stripe.com/api/authentication), and n8n [a test path](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook) that works only while the editor is listening.
- **`Accept`**: Pterodactyl answers a failed login with [a redirect to `/auth/login`](https://github.com/pterodactyl/panel/blob/v2.0.0/bootstrap/app.php) unless the request asks for JSON. Laravel looks at [the first accepted type only](https://github.com/laravel/framework/blob/12.x/src/Illuminate/Http/Concerns/InteractsWithContentTypes.php), and [reqwest sends `*/*` by default](https://github.com/seanmonstar/reqwest/blob/v0.13.5/src/async_impl/client.rs).

## Response shapes

| API | Where a list is | Pagination |
|---|---|---|
| Tebex | [Top-level array, or `data[]`](https://docs.tebex.io/plugin/endpoints) | Page details in the body, on some routes |
| Shopify | [`data.<query>.edges[].node`](https://shopify.dev/docs/api/admin-graphql) | [Cursor](https://shopify.dev/docs/api/usage/pagination-graphql) |
| WooCommerce | Top-level array | [`X-WP-Total` and `Link` headers](https://woocommerce.github.io/woocommerce-rest-api-docs/#pagination), 10 by default |
| Stripe | [`data[]`](https://docs.stripe.com/api/pagination) | `has_more` and the last id |
| PayPal | `transaction_details[]` in transaction search | [Page number](https://developer.paypal.com/api/rest/requests/) |
| Palworld | [`players[]`](https://docs.palworldgame.com/api/rest-api/players) | None |
| Pterodactyl | [`data[].attributes`](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Resources/Api/ApiResourceCollection.php) | `meta.pagination` |
| WHMCS | [`clients.client[]`](https://developers.whmcs.com/api-reference/getclients/) | Offset and count, 25 by default |

- **Empty results change type.** Tebex's `purchaseTotals` is an object, or [an empty array when there is nothing](https://docs.tebex.io/plugin/endpoints), and a payment that isn't found returns a 404 with `[]`.
- **Empty bodies.** Creating a Tebex payment returns [204 with no content](https://docs.tebex.io/plugin/endpoints), so no id to show or record. Palworld documents [a 200 with no schema](https://docs.palworldgame.com/api/rest-api/kick).
- **Money.** Decimal text at WooCommerce ([two decimals](https://woocommerce.github.io/woocommerce-rest-api-docs/#request-response-format)), PayPal and Shopify ([amount and currency](https://shopify.dev/docs/api/admin-graphql/latest/objects/MoneyV2)). Stripe uses [the smallest unit](https://docs.stripe.com/currencies): `1099` is 10.99 USD, but `10` is 10 JPY. Tebex uses text in `/payments` and a number in `/user/{player}`.
- **Dates.** Unix seconds (Stripe, and `time` at Tebex), local time with a separate `_gmt` field ([WooCommerce](https://woocommerce.github.io/woocommerce-rest-api-docs/#order-refund-properties)), server local time that is ["not ISO8601"](https://docs.palworldgame.com/api/rest-api/game-data) (Palworld), and a date in the installation's own format for [WHMCS transactions](https://developers.whmcs.com/api-reference/addtransaction/).

## Finding the right id, and searching by Discord id

| API | Example effect | Id it needs | How to find it | By Discord id |
|---|---|---|---|---|
| Tebex | Note on a payment | Transaction id | [`/user/{player}`](https://docs.tebex.io/plugin/endpoints), Plus plan only. A ban or manual payment takes the player name directly | No: platform id or username |
| Shopify | Refund | Order id, plus the parent transaction for an amount | Customer, then order | If stored as a [custom id](https://shopify.dev/docs/api/admin-graphql/latest/input-objects/CustomerIdentifierInput) |
| WooCommerce | [Refund](https://woocommerce.github.io/woocommerce-rest-api-docs/#create-a-refund) | Order id | [Customer by email](https://woocommerce.github.io/woocommerce-rest-api-docs/#list-all-customers), then orders | No filter documented |
| Stripe | [Refund](https://docs.stripe.com/api/refunds/create) | Charge or PaymentIntent | [Search](https://docs.stripe.com/search), one or two calls | If stored in `metadata` |
| PayPal | [Refund](https://developer.paypal.com/api/payments/v2) | Capture id | [Transaction search](https://github.com/paypal/paypal-rest-api-specifications/blob/main/openapi/reporting_transactions_v1.json): dates required, 31 days at most, up to three hours late | No: custom text is returned but isn't a filter |
| Palworld | [Kick](https://docs.palworldgame.com/api/rest-api/kick) | `userid` | Player list, no filter | No |
| Pterodactyl | Suspend a server | Server id | [`/users/external/{id}`](https://github.com/pterodactyl/panel/blob/v2.0.0/routes/api-application.php) with [`include=servers`](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Resources/Api/Application/UserResource.php) | If stored as `external_id` |
| WHMCS | [Suspend a service](https://developers.whmcs.com/api-reference/modulesuspend/) | Service id | [Client by email](https://developers.whmcs.com/api-reference/getclientsdetails/), then [services](https://developers.whmcs.com/api-reference/getclientsproducts/) | No: [search covers email and names](https://developers.whmcs.com/api-reference/getclients/) |

- A FiveM script needs no lookup: connected players have a [`discord` identifier](https://docs.fivem.net/docs/scripting-reference/runtimes/lua/functions/GetPlayerIdentifiers/). An n8n workflow can do the lookups itself.
- Stripe warns [not to search right after a payment](https://docs.stripe.com/search#data-freshness): new data usually takes up to a minute to appear.

## Errors

| API | Status | Readable message |
|---|---|---|
| Tebex | 4xx | [`error_message`, meant to be shown](https://docs.tebex.io/plugin/error-handling) |
| Shopify | [200 for many errors](https://shopify.dev/docs/api/admin-graphql) | `errors[].message`, or `userErrors[].message` inside the mutation |
| WooCommerce | 4xx, 5xx | [`message`](https://woocommerce.github.io/woocommerce-rest-api-docs/#errors) |
| Stripe | 4xx, 5xx | [`error.message`](https://docs.stripe.com/api/errors) |
| PayPal | 4xx, 5xx | [`details[].description` or `message`; `error_description` for login errors](https://developer.paypal.com/api/rest/responses/) |
| Palworld | [400, 401](https://docs.palworldgame.com/api/rest-api/kick) | Not documented |
| Pterodactyl | 4xx, 5xx | [`errors[].detail`](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Exceptions/ApiErrorResponse.php) |
| FiveM | Set by the script | The server's own [404 and 429 are plain text](https://github.com/citizenfx/fivem/blob/master/code/components/citizen-server-impl/src/ResourceHttpHandler.cpp) |
| WHMCS | Not documented | [`result` is `success` or `error`](https://developers.whmcs.com/api-reference/addcredit/) |
| n8n | [500 if the workflow fails](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.respondtowebhook) | Chosen by the owner |

- Shopify confirms success [only when both error lists are empty](https://shopify.dev/docs/api/admin-graphql), and warns that some errors arrive after the change was saved.
- n8n answers [200 with a standard message](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.respondtowebhook) when the workflow ends without replying, and [200 without running](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook) when its "Only Run If" filter doesn't match.

## Slow operations

- **Queued**: Tebex commands wait until [the game server asks for them](https://docs.tebex.io/plugin/endpoints).
- **Pending**: refunds can stay pending at [Stripe](https://docs.stripe.com/refunds) and [PayPal](https://github.com/paypal/paypal-rest-api-specifications/blob/main/openapi/payments_payment_v2.json).
- **Accepted only**: Pterodactyl returns [204 for a console command](https://github.com/pterodactyl/panel/blob/v2.0.0/app/Http/Controllers/Api/Client/Servers/CommandController.php), without its output. Palworld's [shutdown waits](https://docs.palworldgame.com/api/rest-api/shutdown) for a set time. n8n's default "Immediately" mode answers [before the workflow finishes](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook).
- **Timeouts**: n8n Cloud [cuts requests at 100 seconds](https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook/common-issues). FiveM waits [300 seconds](https://github.com/citizenfx/fivem/blob/master/code/components/citizen-server-net/include/HttpServerManager.h) for a script that never replies.
- No API here documents a callback address sent with each request. Late results come from polling or from a webhook set up beforehand.

## Idempotency and rate limits

| API | Idempotency | Rate limit |
|---|---|---|
| Stripe | [`Idempotency-Key` header](https://docs.stripe.com/api/idempotent_requests), kept at least 24 hours | [429 with a reason header](https://docs.stripe.com/rate-limits) |
| PayPal | [`PayPal-Request-Id` header](https://developer.paypal.com/api/rest/reference/idempotency/), on some routes | [Unpublished, 429](https://developer.paypal.com/api/rest/reference/rate-limiting/) |
| Shopify | [`@idempotent(key: …)` in the query](https://shopify.dev/docs/api/usage/idempotent-requests), [required for refunds since 2026-07](https://shopify.dev/docs/api/admin-graphql/latest/mutations/refundCreate) | [Query cost, reported in a 200](https://shopify.dev/docs/api/usage/response-codes) |
| Tebex | None documented | [500 requests per 5 minutes](https://docs.tebex.io/plugin/rate-limits) |
| Pterodactyl | None found | [256 per minute by default](https://github.com/pterodactyl/panel/blob/v2.0.0/config/http.php) |
| FiveM | Up to the script | [10 per second per address, bursts of 25](https://github.com/citizenfx/fivem/blob/master/code/components/citizen-server-impl/src/ResourceHttpHandler.cpp) |
| WooCommerce, Palworld, WHMCS, n8n | None documented | None documented |

A retry must reuse the first key, so the key belongs to the Run, not to the attempt. Stripe [replays the first answer, even a 500](https://docs.stripe.com/api/idempotent_requests), and refuses a reused key with different content. WHMCS has no such key, but refuses [a second transaction with the same `transid`](https://developers.whmcs.com/api-reference/addtransaction/).

## Webhooks they send

| Sender | Signature | Retries | Custom header |
|---|---|---|---|
| Tebex | [`X-Signature`: HMAC-SHA256 of the body's SHA-256](https://docs.tebex.io/developers/webhooks/overview) | Several, count not given | None documented |
| Shopify | [`X-Shopify-Hmac-Sha256`, base64](https://shopify.dev/docs/apps/build/webhooks/verify-deliveries) | [8 in 4 hours, then unsubscribed](https://shopify.dev/docs/apps/build/webhooks/troubleshoot) | None documented |
| WooCommerce | [`X-WC-Webhook-Signature`, base64 HMAC-SHA256](https://woocommerce.github.io/woocommerce-rest-api-docs/#webhooks) | None found. [Disabled after repeated failures](https://woocommerce.com/document/webhooks/) | Only with [PHP code](https://github.com/woocommerce/woocommerce/blob/trunk/plugins/woocommerce/includes/class-wc-webhook.php) |
| Stripe | [`Stripe-Signature`: HMAC-SHA256 with a timestamp](https://docs.stripe.com/webhooks) | Up to 3 days | None documented |
| PayPal | [Certificate signature over the ids, time and CRC32](https://developer.paypal.com/api/rest/webhooks/rest/) | [25 in 3 days](https://developer.paypal.com/api/rest/webhooks/) | None documented |
| Pelican (Pterodactyl fork) | None found | [None for the regular type](https://github.com/pelican-dev/panel/blob/main/app/Jobs/ProcessWebhook.php) | [Yes](https://github.com/pelican-dev/panel/blob/main/app/Extensions/Webhooks/Schemas/RegularSchema.php) |

- All send JSON. Signatures cover the raw body, so it must be checked before it is parsed.
- Before it sends anything, Tebex requires [a reply that repeats the id](https://docs.tebex.io/developers/webhooks/overview) of a validation message.
- Shopify allows [five seconds](https://shopify.dev/docs/apps/build/webhooks/verify-deliveries#https-delivery-considerations) for a reply. PayPal delivers only to [HTTPS on port 443](https://developer.paypal.com/api/rest/webhooks/rest/).
- Pelican refuses [private addresses unless they are allowed](https://github.com/pelican-dev/panel/blob/main/app/Extensions/Webhooks/Schemas/BaseSchema.php) by an environment variable.
- FiveM scripts ([`PerformHttpRequest`](https://docs.fivem.net/docs/scripting-reference/runtimes/lua/functions/PerformHttpRequest/)) and n8n can call Rustmail with any header. n8n could translate the other webhooks.
- No outgoing webhooks were found for Palworld, Pterodactyl 2.0.0 or WHMCS, which runs [PHP hooks](https://developers.whmcs.com/hooks/) instead.

## Not verified

- **WHMCS errors**: the HTTP status, and the name of the message field (`message` in forum posts). Send a wrong key to a test installation.
- **Palworld**: the body of successful actions, the format of errors, and the Basic username. Try them on a local server.
- **PayPal**: whether the transaction id from search can be used directly as a capture id. Try it in the sandbox.
- **Shopify**: whether one nested query can replace the two lookups. Try it on a development store.
- **WooCommerce**: whether `search` on customers or orders reads custom fields. Try it on a test store.
- **Custom webhook headers** at Tebex, Shopify, Stripe and PayPal: absent from the pages read, which doesn't prove they are impossible. Look at each dashboard.
- **Tebex**: the status code sent when the rate limit is reached.
- The counts describe these ten APIs, not the market.
