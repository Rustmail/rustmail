# How to send requests safely to an address an admin typed

Checked on 2026-12-31.

Versions read: reqwest 0.13.5, hyper-util 0.1.14, tower-http 0.6.11, tokio-tungstenite 0.21.0, as pinned in Rustmail's `Cargo.lock`. "Tested" means a small program using those versions, on Linux, showed it.

## What this means for the design

- **An IP address written in the URL never reaches a custom DNS resolver.** A resolver alone leaves `http://127.0.0.1` open, so the host must also be checked before the request. *Which addresses a Connection may reach.*
- **For names, the resolver is the right place.** reqwest connects to exactly the addresses it returns, with no second lookup, which closes DNS rebinding. *Which addresses a Connection may reach; Where the shared Run code lives.*
- **Following redirects leaks Secrets.** reqwest removes `Authorization` and `Cookie` when the host changes, but keeps headers such as `X-API-Key`, the body on 307/308, and the old URL in `Referer`. In 0.13.5, two redirects in a row can also bring `Authorization` back. *What a Connection holds; How Secrets are stored, replaced and kept hidden.*
- **A proxy variable disables every address check.** reqwest reads `HTTP_PROXY` and similar by default, and the proxy then picks the final address. *Which addresses a Connection may reach.*
- **reqwest has no default timeout and no response size limit.** Rustmail must set both. *What happens when a Run goes wrong; How a response is read.*
- **TLS, proxy, resolver and redirect settings belong to the client, not the request.** Connections with different settings need different clients. *What a Connection holds; Where the shared Run code lives.*
- **Trusting a certificate isn't always enough.** The self-signed certificate that `openssl req -x509` makes by default is refused even when it's added as trusted. *What a Connection holds.*
- **With Docker, "the same machine" is a private address, not loopback.** An exception for loopback only wouldn't help those owners. *Which addresses a Connection may reach.*
- **All four applications compared leave this setting to the operator or an instance administrator**, not to the person who writes the integration. *Which addresses a Connection may reach; Which Panel permissions Actions need.*
- **RCON and WebSocket can share the same check** if Rustmail opens the TCP connection itself. The usual `connect_async` offers no place for it. *How Actions work over RCON and WebSocket.*

## Checking the address that is really connected to

hyper-util first tries to read the host as an IP address. If that works, it [connects without calling the resolver](https://docs.rs/hyper-util/0.1.14/src/hyper_util/client/legacy/connect/http.rs.html#539-556). Otherwise it calls the resolver and tries the returned addresses.

| Hook | What it sees | What it misses |
|---|---|---|
| Host of the parsed URL, before sending | IP addresses, port, scheme | What a name resolves to |
| [`dns_resolver`](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.dns_resolver) | Every name, and the addresses that will be used | IP addresses in the URL, the port, names given to [`resolve()`](https://docs.rs/reqwest/0.13.5/src/reqwest/dns/resolve.rs.html#148-158), anything behind a proxy |
| [`connector_layer`](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.connector_layer) | The real peer address, in every case without a proxy | Runs after TCP and TLS are set up |
| [`Response::remote_addr()`](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html#method.remote_addr) | The real peer address | Too late: the request has been sent |
| Firewall or container network | Everything | Only the operator can set it up |

Two combinations cover both names and IP addresses:

- **URL check and resolver.** A refused address is never contacted. If redirects are followed, each new URL needs the same check.
- **`connector_layer`.** One place for everything, redirects included. Tested: a refused address got a TCP connection but no HTTP request. It needs `tower` and `hyper-util` as direct dependencies, and reading the peer address there isn't documented by reqwest.

**DNS rebinding.** OWASP asks that the client [connect only to validated addresses, and keep the original name](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html) for `Host`, SNI and the certificate. A custom resolver does this. Tested: a certificate for another name was still refused.

**Open connections are reused.** They are kept [by scheme, host and port](https://docs.rs/hyper-util/0.1.14/src/hyper_util/client/legacy/client.rs.html#93), for [90 seconds idle by default](https://docs.rs/reqwest/0.13.5/src/reqwest/async_impl/client.rs.html#283-320). Tested: three requests, one lookup. A stricter rule therefore applies late unless the client is rebuilt or reuse is turned off.

**Several DNS answers.** reqwest tries the others when one fails, so each must be checked. There are two approaches:

- Refuse the name if any address is forbidden, as [GitLab does](https://gitlab.com/gitlab-org/gitlab/-/blob/master/gems/gitlab-http/lib/gitlab/http_v2/url_blocker.rb).
- Skip the forbidden ones and use the rest, as [Mattermost does](https://github.com/mattermost/mattermost/blob/master/server/public/shared/httpservice/client.go).

**Odd notations.** The `url` crate turns them into normal addresses, following the [URL standard](https://url.spec.whatwg.org/#concept-ipv4-parser).

| Typed | Result (tested) |
|---|---|
| `127.1`, `2130706433`, `0x7f.1`, `0177.0.0.1`, `127.0.0.1.`, full-width digits | `127.0.0.1` |
| `0`, `0.0.0.0` | `0.0.0.0`, which reaches the local machine on Linux |
| `[::ffff:127.0.0.1]` | Stays IPv6, and reaches `127.0.0.1` |

So check the parsed host, never the typed text. An RCON address doesn't go through that crate, but the system resolver accepts the same notations (tested). There, check the resulting address.

## Which ranges count as what

The sources are the IANA registries for [IPv4](https://www.iana.org/assignments/iana-ipv4-special-registry/iana-ipv4-special-registry.xhtml) and [IPv6](https://www.iana.org/assignments/iana-ipv6-special-registry/iana-ipv6-special-registry.xhtml).

| Group | Ranges | Stable Rust method |
|---|---|---|
| Loopback | `127.0.0.0/8`, `::1` | `is_loopback` |
| Unspecified | `0.0.0.0/8`, `::` | `is_unspecified`, for the single addresses only |
| Private | `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `fc00::/7` | `is_private`, `is_unique_local` |
| Link-local | `169.254.0.0/16`, `fe80::/10` | `is_link_local`, `is_unicast_link_local` |
| Shared (carrier NAT) | `100.64.0.0/10` | None |
| IPv4 inside IPv6 | `::ffff:0:0/96`, `64:ff9b::/96`, `64:ff9b:1::/48`, `2002::/16`, `2001::/32` | `to_canonical`, for the first only |
| Other special use | `192.0.0.0/24`, `198.18.0.0/15`, `240.0.0.0/4`, documentation ranges | Partial |
| Multicast ([separate registry](https://www.iana.org/assignments/multicast-addresses)) | `224.0.0.0/4`, `ff00::/8` | `is_multicast` |

- `is_global`, which would cover most of this, is [still nightly-only](https://doc.rust-lang.org/stable/std/net/struct.Ipv4Addr.html#method.is_global). Rustmail needs its own table. `ipnet`, already in `Cargo.lock`, reads ranges such as `10.0.0.0/8`.
- IANA marks `64:ff9b::/96` as globally reachable, yet such an address can hold a private IPv4 address. OWASP says to [convert to IPv4 before comparing](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html).

**Cloud metadata** can hand out the machine's credentials. Not all of these addresses are link-local:

| Provider | Address | Group |
|---|---|---|
| [AWS](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instancedata-data-retrieval.html) | `169.254.169.254`, `fd00:ec2::254` | Link-local, private |
| AWS containers: [ECS](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/task-iam-roles.html), [EKS](https://docs.aws.amazon.com/eks/latest/userguide/pod-id-how-it-works.html) | `169.254.170.2`, `169.254.170.23` | Link-local |
| [Google Cloud](https://docs.cloud.google.com/compute/docs/metadata/querying-metadata) | `169.254.169.254`, `fd20:ce::254`, `metadata.google.internal` | Link-local, private |
| [Azure](https://learn.microsoft.com/en-us/azure/virtual-machines/instance-metadata-service) | `169.254.169.254` | Link-local |
| Azure [platform address](https://learn.microsoft.com/en-us/azure/virtual-network/what-is-ip-address-168-63-129-16) | `168.63.129.16` | **Public** |
| [Oracle Cloud](https://docs.oracle.com/en-us/iaas/Content/Compute/Tasks/gettingmetadata.htm) | `169.254.169.254`, `fd00:c1::a9fe:a9fe` | Link-local, private |
| [Alibaba Cloud](https://www.alibabacloud.com/help/en/ecs/user-guide/view-instance-metadata) | `100.100.100.200` | Shared |

Three of them sit inside `fc00::/7`, so allowing all private IPv6 addresses also allows them.

**Rustmail itself.** It listens on `0.0.0.0:3002` by default, so it answers on loopback and on each address of the machine, public ones included. GitLab and Mattermost both refuse [every address of their own network interfaces](https://github.com/mattermost/mattermost/blob/master/server/public/shared/httpservice/client.go), because a call to the machine's public address goes through loopback. Another sign, tested on Linux: both ends of such a connection have the same IP address. Neither method recognises the panel's public name behind a router or a reverse proxy.

**Docker.** Inside a container, loopback is the container. Its host is reached through [`host.docker.internal`](https://docs.docker.com/reference/cli/docker/container/run/#add-host), an internal address of the host. Docker's default networks [start at `172.17.0.0/16`](https://docs.docker.com/engine/network/), in the private range.

## Redirects and credentials

reqwest follows [up to 10 redirects](https://docs.rs/reqwest/0.13.5/src/reqwest/redirect.rs.html) by default. When the host, port or scheme changes, it removes [five headers](https://docs.rs/reqwest/0.13.5/src/reqwest/redirect.rs.html#239-252). Tested, on a redirect to another host:

| Part of the request | 301, 302 after a POST | 307, 308 |
|---|---|---|
| `Authorization`, `Cookie` | Removed | Removed |
| `X-API-Key` and other custom headers | **Sent** | **Sent** |
| Body | Dropped, becomes a GET | **Sent** |
| Query of the first URL, through `Referer` | **Sent** | **Sent** |

`Referer` isn't added when going from HTTPS to HTTP, and `referer(false)` turns it off.

**A fixed bug in the current version.** Take a redirect from A to B, then from B to B. With 0.13.5, the last request carries `Authorization` and `Cookie` again (tested). [tower-http 0.7.0](https://github.com/tower-rs/tower-http/blob/main/tower-http/CHANGELOG.md#070) fixed it, and [reqwest 0.13.6](https://github.com/seanmonstar/reqwest/blob/master/CHANGELOG.md), released on 2026-12-29, uses that version. The same test passes there. The custom headers, the body and `Referer` still leak.

The options:

- **Never follow**, with `redirect::Policy::none()`. The 3xx response comes back as it is. [OWASP recommends this](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html). An API that moved then needs its address changed by hand.
- **Follow only on the same scheme, host and port**, with a custom policy. The policy sees the next URL but can't do a DNS lookup, so names still depend on the resolver.
- **Follow by hand**, building each request again with the same checks and choosing what to send.

## Proxy environment variables

By default, reqwest uses the [system proxy](https://docs.rs/reqwest/0.13.5/src/reqwest/async_impl/client.rs.html#416-420): [`HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY`](https://github.com/hyperium/hyper-util/blob/v0.1.14/src/client/proxy/matcher.rs) in either case, then the system settings on Windows and macOS.

Tested with `HTTP_PROXY` set: the custom resolver wasn't called, `http://169.254.169.254` went to the proxy, and a plain HTTP request gave it the `Authorization` header. `connector_layer` sees only the proxy's address.

- **Ignore proxies**, with `no_proxy()`. The checks hold, but a machine that can only go out through a proxy can't use Actions.
- **Honour them.** The proxy must then do the filtering. GitLab turns off its rebinding protection [when a proxy is used](https://gitlab.com/gitlab-org/gitlab/-/blob/master/gems/gitlab-http/lib/gitlab/http_v2/url_blocker.rb).
- **A Rustmail setting**, separate from the environment, so that the operator chooses knowingly.

## Limits on size and time

| Limit | reqwest 0.13.5 | Notes |
|---|---|---|
| Total time | `timeout`, none by default | Covers connection, redirects and body. Can be [set per request](https://docs.rs/reqwest/0.13.5/reqwest/struct.RequestBuilder.html#method.timeout) |
| Connection | `connect_timeout`, none by default | [Covers DNS, TCP and TLS together](https://docs.rs/reqwest/0.13.5/src/reqwest/connect.rs.html#904-960) |
| Silence | `read_timeout`, none by default | Starts again after each read. A server that sends slowly but steadily never triggers it (tested) |
| Body size | None | `bytes()`, `text()` and `json()` read everything |
| Response headers | [About 400 KB](https://docs.rs/hyper/1.13.1/src/hyper/proto/h1/io.rs.html#23) in HTTP/1, [16 KB](https://docs.rs/hyper/1.13.1/src/hyper/proto/h2/client.rs.html#52) in HTTP/2 | 500 KB refused in HTTP/1 (tested) |

- **Body size.** Read with [`chunk()`](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html#method.chunk), count, and stop at the limit. `content_length()` can only refuse early: it's empty for chunked responses (tested).
- **Decompression** is off in Rustmail today, because none of the [four features](https://docs.rs/crate/reqwest/0.13.5/features) is enabled. reqwest then doesn't ask for compression, and a server that compresses anyway gives unreadable bytes (tested). If a feature is enabled, `chunk()` returns decompressed data, so the count still protects memory.
- **Retries.** reqwest repeats a request by itself only when an [HTTP/2 server says it wasn't processed](https://docs.rs/reqwest/0.13.5/src/reqwest/retry.rs.html#273-316). `retry::never()` turns that off.

**What errors reveal.** reqwest's error text contains the full URL, query included, unless [`without_url()`](https://docs.rs/reqwest/0.13.5/reqwest/struct.Error.html#method.without_url) is called. Its causes tell a refused connection, an unreachable network and a timeout apart, and a certificate error lists the names the certificate covers (tested). Shown as they are, they let an admin map the network.

## TLS

Without extra settings, Linux builds use the [system's certificate store](https://docs.rs/rustls-platform-verifier/0.6.2/src/rustls_platform_verifier/verification/others.rs.html). An operator can already replace it with [`SSL_CERT_FILE`](https://docs.rs/rustls-native-certs/0.8.3/rustls_native_certs/), with no change to Rustmail (tested). That file must also hold the public authorities, because Rustmail's own HTTPS requests use it too.

| Server certificate | Added as trusted | All checks off |
|---|---|---|
| Signed by a private authority | Works | Works |
| Self-signed, `CA:FALSE` | Works | Works |
| Self-signed, `CA:TRUE`, the `openssl req -x509` default | **Refused**: `CaUsedAsEndEntity` | Works |
| Valid, but for another name | Refused | Works |

- **Adding an authority**: `tls_certs_merge` keeps the system store, `tls_certs_only` replaces it.
- **Ignoring only the name** needs [`tls_certs_only`](https://docs.rs/reqwest/0.13.5/src/reqwest/async_impl/client.rs.html#734-742), otherwise the client can't be built.
- **`tls_danger_accept_invalid_certs`** accepts any certificate from anyone, so Secrets can be intercepted.
- **Accepting one exact certificate** isn't a reqwest option. It needs a custom rustls verifier passed through [`tls_backend_preconfigured`](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.tls_backend_preconfigured), which reqwest calls brittle. It would cover the `CA:TRUE` case.
- **Client certificates** work with `Identity::from_pem`, given the certificate and an unencrypted key in PEM (tested). `.p12` files need the `native-tls` feature.

## How comparable applications allow internal addresses

| | Default for internal addresses | Exception made in | Can name | Notes |
|---|---|---|---|---|
| [GitLab](https://docs.gitlab.com/security/webhooks/) webhooks | Refused | Admin area | Name, IP, range, port | Metadata addresses stay refused whatever the list says, since 19.5 |
| [Mattermost](https://docs.mattermost.com/administration-guide/configure/environment-configuration-settings.html) integrations | Refused | Configuration file, environment, system console | Name, IP, range | An allowed name skips the address check. Addresses set only by system admins aren't filtered |
| [n8n](https://docs.n8n.io/deploy/host-n8n/configure-n8n/basic-configuration/use-environment-variables/ssrf-protection.md) | **Allowed**: protection is off by default | Environment only | Name with `*.`, range | Off so that existing setups don't break. An allowed name skips the address check |
| [Grafana](https://grafana.com/docs/grafana/latest/setup-grafana/configure-grafana/#data_source_proxy_whitelist) data sources | **Allowed** | Configuration file, environment | Exact host and port | Once filled, the list applies to every address. It compares [text only](https://github.com/grafana/grafana/blob/main/pkg/api/pluginproxy/ds_proxy.go), without DNS |
| [Grafana](https://grafana.com/docs/grafana/latest/setup-grafana/configure-grafana/#allowed_git_urls) Git repositories | Refused | Configuration file, environment | Name, port, IP, range | A newer setting, the opposite default |

- **Allowing a name means trusting its DNS.** n8n warns to allow only names [within your control](https://docs.n8n.io/deploy/host-n8n/configure-n8n/security/enable-ssrf-protection.md). With an allowed range, the address is still checked.
- **Error messages.** Mattermost names the setting to change, and the refused address. n8n tells the user to ask their administrator.
- n8n and OWASP both advise a firewall as well.

## RCON and WebSocket

Both start with a TCP connection, so one function can serve them: resolve, check every address, then connect to the checked address rather than to the name.

- **RCON.** [`TcpStream::connect`](https://docs.rs/tokio/latest/tokio/net/struct.TcpStream.html#method.connect) with a name does its own lookup, with no hook. Use `lookup_host`, check, and connect to the result.
- **WebSocket, tokio-tungstenite.** [`connect_async`](https://docs.rs/tokio-tungstenite/0.21.0/src/tokio_tungstenite/connect.rs.html#52-80) also does its own lookup. [`client_async_tls_with_config`](https://docs.rs/tokio-tungstenite/0.21.0/tokio_tungstenite/fn.client_async_tls_with_config.html) accepts a connection that is already open (tested). It follows no redirect. Messages are limited to [64 MiB by default](https://docs.rs/tungstenite/0.21.0/tungstenite/protocol/struct.WebSocketConfig.html), which can be lowered.
- **WebSocket through reqwest.** An HTTP/1.1 upgrade, then `from_raw_socket`, reuses all the HTTP settings (tested). `ws://` must be written as `http://`, and Rustmail must check the handshake itself.
- **TLS differs.** Rustmail's build of tokio-tungstenite uses a built-in list of authorities and an older rustls (0.22). `SSL_CERT_FILE` and certificates added for HTTPS don't apply to `wss://` unless they are set up a second time. The reqwest route avoids this.
- Proxy variables affect neither RCON nor `connect_async`.

## Not verified

- **Windows and macOS.** All tests ran on Linux. `0.0.0.0`, IPv4-mapped addresses, proxy settings and certificate checks may differ. Run the same tests there.
- **NAT64 and 6to4.** No such network was available. That they reach private IPv4 addresses comes from OWASP and the address format.
- **HTTP/2.** The size and redirect tests used HTTP/1.1. The HTTP/2 header limit and the retry rule come from the source only.
- **n8n's enforcement.** Its behaviour comes from its documentation, not its code.
- **`192.0.0.192`.** GitLab lists it as an old Oracle Cloud metadata address. Oracle's current page doesn't mention it.
- **Pinning one certificate** through `tls_backend_preconfigured` was read, not tried.
- **`connector_layer` after an update.** Reading the peer address there relies on types that reqwest doesn't name. It also worked with 0.13.6. A test in Rustmail would catch a change.
