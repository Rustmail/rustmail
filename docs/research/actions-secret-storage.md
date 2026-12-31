# How self-hosted applications protect stored credentials

Checked on 2026-12-31.

Source links point to the commit that was read. "Tested" means a small program run for this ticket, with the versions Rustmail locks: SQLite 3.46.0 (libsqlite3-sys 0.30.1) and reqwest 0.13.5.

## What this means for the design

- **With the key on the same machine, encryption mostly protects copies of the database file.** It does nothing against someone who can read files as the Rustmail user, or run code in its process. The docs should say so plainly. *How Secrets are stored, replaced and kept hidden; Does the whole design hold against its threats.*
- **The documented backups decide whether it helps.** Copying only `db.sqlite` protects the Secrets but loses a key kept in another file. Archiving the whole volume keeps both together, so it protects nothing. *How Secrets are stored, replaced and kept hidden.*
- **In the documented Docker setup, `/app/db` is the only place Rustmail can write that outlives the container.** A key generated at first start can only go there, next to the database, unless the setup changes. *How Secrets are stored, replaced and kept hidden.*
- **A shipped default key can't be taken back.** Grafana and Gitea both still have theirs. *How Secrets are stored, replaced and kept hidden.*
- **A missing key and a wrong key need different handling from a first start.** Creating a new key when encrypted Secrets already exist hides the problem until a Run fails. *How Secrets are stored, replaced and kept hidden; What happens when a Run goes wrong.*
- **Rotation needs a key identifier or a list of keys from the first version.** n8n added one later, and older versions can't read the new format. *Which tables store Connections, Actions and Runs.*
- **Write-only fields leak through the address.** In Grafana, people who could edit or test a contact point pointed it at their own server and received the stored credentials. Encryption doesn't help here. *How Secrets are stored, replaced and kept hidden; Which Panel permissions Actions need; How an admin tests an Action.*
- **Run history is the most frequent leak found.** n8n published at least five advisories in 2026 about credentials saved with a run, four of them through an error. *What is recorded about a Run, and who can look it up; What happens when a Run goes wrong.*
- **`reqwest` errors print the full address, query included.** A Secret sent as a query parameter reaches any log or message that shows the error. *What a Connection holds; What happens when a Run goes wrong.*
- **No new crate is strictly needed to encrypt.** `ring` and `aws-lc-rs` are already compiled in. The usual pure Rust choice adds six small crates. *How Secrets are stored, replaced and kept hidden.*

## What encryption at rest protects against

Rustmail's Discord token and OAuth secret already sit in plain text in [`config.toml`][cfg], unless environment variables provide them. Encrypting Secrets in the database protects those Secrets, not the bot itself.

| Situation | Does it help? |
| - | - |
| `db.sqlite` alone is copied, sent for debugging or leaked | Yes, if the key isn't in that file |
| Someone can query the database but not read files | Yes |
| Backup of the database only ([Docker guide][dk-backup]) | Yes, but the key must be saved separately |
| Backup of the whole volume, with the key in it | No |
| `config.toml` and database synced together ([production guide][prod-backup]) | No, if the key is in `config.toml` |
| A bug that lets a visitor read any file | No, if Rustmail's user can read the key |
| Root, the same system user, or code running in Rustmail | No |
| A person with panel access, or an External system that repeats the request | No, that depends on the API and on filtering |
| Database on another server ([#443][i443]) | Yes, the key is then on a different machine |

OWASP describes the same limit. Keys should be [stored apart from the data][owasp-sep], so that a directory traversal or an SQL injection doesn't give both. Where they can't be, a second layer of keys has [limited value][owasp-sep].

The file-read case is real:

- **n8n, CVE-2026-21858**: an [unauthenticated file read][n8n-21858]. The researchers read [the SQLite database, then the key in `~/.n8n/config`][cyera], and forged an admin session. Both files are in the same folder by default.
- **Gitea, CVE-2026-59774**: an [unauthenticated file read][gitea-59774] exposed `app.ini`, the file that also holds `SECRET_KEY`.
- **Grafana, CVE-2021-43798**: a [path traversal][graf-43798] gave access to local files.

### Old values stay in the SQLite file

SQLite's `secure_delete` is [normally off][sq-pragma], and a replaced value can stay in the file. Tested with Rustmail's SQLite version in WAL mode: after a `DELETE` or an `UPDATE`, the old text was still in `db.sqlite`, even after a checkpoint. It was gone after a checkpoint with `secure_delete` on, or after `VACUUM`. If a Secret is encrypted before its first write, only old ciphertext is left behind.

The [WAL file is part of the database][sq-wal] too, so a copy of a running instance has to include it.

## Where the key can live

| Place | For | Against |
| - | - | - |
| Environment variable | Easy in Compose. Not in the volume or its backups. | Visible to `docker inspect`, whose answer includes [the container's `Env`][moby], and in [`/proc/<pid>/environ`][environ]. [Docker][dk-env], [systemd][sd-env] and [OWASP][owasp-env] advise against it for secrets. |
| File named by a variable (`..._FILE`) | Works with Docker secrets. [n8n][n8n-file] and [Vaultwarden][vw-file] support it. | One more file to create and back up. |
| `config.toml` | Already exists, already secret. | Often backed up with the database. The Docker guide mounts it read-only, so Rustmail can't write a key there. The panel's configuration page also reads and rewrites this file. |
| Generated file next to the database | Nothing to set up. Survives container updates. | In the same volume and the same volume backup. Missing from a copy of `db.sqlite` alone. |
| Inside the database | Nothing to lose. | Protects nothing. |

Details for Docker users:

- Files written outside a volume [disappear with the container][dk-storage]. The [update steps][dk-update] in the Docker guide remove it, so a key in `/app` itself would be lost at the first update.
- Compose mounts secrets as files in [`/run/secrets/<name>`][dk-secrets]. When the secret comes from a file, [`uid`, `gid` and `mode` are silently ignored][dk-spec]. Rustmail runs as UID 1000, so that user must be able to read the file on the host.

Outside Docker, systemd can pass a file with [`LoadCredential=`][sd-env], which a `_FILE` setting can read.

These places can be combined: n8n uses the variable if it is set, and [generates a key otherwise][n8n-src].

## How comparable applications do it

| | Key | First start | Cipher |
| - | - | - | - |
| **n8n** | `N8N_ENCRYPTION_KEY`, or `~/.n8n/config` | [Generates 24 random bytes][n8n-src], file mode `0600` | [AES-256-CBC][n8n-cbc] for the original format, AES-256-GCM to [protect the data keys][n8n-cipher] |
| **Grafana** | `secret_key` in its configuration | [Same default for everyone][graf-ini] | [AES-CFB][graf-enc], AES-GCM in Enterprise |
| **Gitea** | `SECRET_KEY` or `SECRET_KEY_URI` in `app.ini` | [Web installer generates it][gitea-inst]. If empty, a [fixed value from the source][gitea-sec] is used | [AES-CFB][gitea-aes] |
| **Home Assistant** | None | Nothing to do | None: [`secrets.yaml` isn't encrypted][ha-sec]. Data from the UI goes to a [JSON store][ha-store] that doesn't ask for private file permissions, so it is [written as `0644`][ha-file] |
| **Vaultwarden** | None for its own settings | Generates [`rsa_key.pem`][vw-key], which signs sessions | None: `config.json` holds the [admin token and SMTP password in plain text][vw-backup]. Users' vaults are encrypted by their own keys |

Home Assistant and Vaultwarden show that plain storage is an accepted choice, when it is documented. Home Assistant puts the protection on the copies instead: its [backups are encrypted by default][ha-kit], and it gives the admin an "emergency kit" file holding the key.

### Lost or changed key

| | What happens |
| - | - |
| **n8n** | [Refuses to start][n8n-src] if the variable and the file differ. With a lost key, [credentials must be created again][n8n-key]. |
| **Grafana** | `secret_key` [can't be changed][graf-conf] without updating the data source settings. |
| **Gitea** | Keeps running. Workflow secrets it can't decrypt are [logged and skipped][gitea-skip], so a job starts without them. Users report [login errors and rows to delete by hand][gitea-16832]. |
| **Home Assistant** | A backup whose key is lost [can't be restored][ha-kit]. |

### Rotation

- **n8n** has two layers: the instance key protects data keys stored in the database, and only [data keys rotate][n8n-rot]. Values start with [a key id][n8n-cipher], and are encrypted again when next saved. The instance key itself can't change: if it leaks, the documented answer is [a new instance and new credentials][n8n-rot].
- **Grafana** uses the same two layers. Rotating data keys [doesn't re-encrypt existing secrets][graf-enc], which is a separate command.
- **Gitea** has no rotation. The [request][gitea-16832] has been open since 2021, and is the reason given in the code for [keeping the public default][gitea-sec].
- **Airflow** accepts [a list of keys][airflow]: add the new one first, run a command that re-encrypts everything, then remove the old one.

Rotating the encryption key doesn't undo a leak. n8n says to also [replace the credentials at their source][n8n-rot], because the old key still opens old copies.

### Known mistakes

| Mistake | Example |
| - | - |
| Public default key | Grafana's is in [`defaults.ini`][graf-ini]. A [built-in check][graf-adv] now reports it as high severity. |
| Encryption without authentication | n8n, [CVE-2026-154448][n8n-oracle]: different error messages let an attacker recover values encrypted in CBC mode, without the key. |
| Decrypting what a visitor sends | Grafana, [CVE-2026-88960][graf-88960]: the login page decrypted any value from the database placed in a cookie. A stolen backup was enough. |
| Stored Secret sent to a new address | Grafana, [CVE-2025-12141][graf-12141] and [CVE-2026-107561][graf-107561]: through the test function of a contact point. |
| Secret following a redirect | n8n, [GHSA-prmc-fg87-r4gh][n8n-redirect]: credentials were sent again to another origin. |
| Secret saved with a run | n8n, inside errors: [GraphQL][n8n-graphql], [Strapi and others][n8n-strapi], [Git and others][n8n-git], [SeaTable][n8n-seatable]. In normal run data: [custom headers of language model nodes][n8n-llm]. |

Authenticated encryption answers the second row. Binding each value to its place would answer the third: the encryption crates below accept ["associated data"][aead-aad], such as the Connection's id and the field name. Tested with `chacha20poly1305`: a value moved to another row, changed by one bit, or opened with another key fails each time with the same error, which gives no detail.

### Showing a Secret that can't be read

- Grafana returns only [which fields are set][graf-ds]: `"secureJsonFields": {"basicAuthPassword": true}`.
- n8n returns [a fixed marker][n8n-blank], and keeps the stored value if the marker comes back.
- Vaultwarden returns [`***`][vw-mask].

n8n credentials can also carry a list of [allowed domains][n8n-domains]. It was [bypassed][n8n-bypass] in nodes that didn't check it.

## Rust crates

Versions and dates come from crates.io, advisories from the [RustSec database][rustsec].

| Crate | Latest | In `Cargo.lock` | Audit and state |
| - | - | - | - |
| [`chacha20poly1305`][c-chacha] | 0.11.0, June 2026 | No. Adds 6 crates | [One NCC Group audit][chacha-audit], no significant finding (2020). No advisory |
| [`aes-gcm`][c-aesgcm] | 0.11.1, August 2026 | No. Adds 10 crates | [Same audit][aesgcm-audit]. [One advisory][rs-aesgcm], fixed in 0.10.3 |
| [`aes-gcm-siv`][c-siv] | 0.12.1, August 2026 | No | [Never audited][siv-audit] |
| [`aws-lc-rs`][c-aws] | 1.20.0, December 2026 | Yes, 1.18.1, through rustls | Maintained by AWS. A [FIPS variant][aws-readme] exists. C code, already built for every release target |
| [`ring`][c-ring] | 0.17.14, March 2025 | Yes, 0.17.14, through rustls | Repository active. An "unmaintained" advisory was [withdrawn in 2025][rs-ring] |
| [`age`][c-age] | 0.13.0, December 2026 | No. Adds about 60 crates | Made for files. Versions before 1.0 are [described as beta][age-beta] |
| [`orion`][c-orion] | 0.18.2, December 2026 | No | [No third-party audit][orion-audit]. Five advisories, all fixed |
| [`secrecy`][c-secrecy] | 0.10.3, October 2024 | Yes, 0.8.0, through serenity | Small, no advisory. 0.10 has a [different API][secrecy-log], so both versions would be present |
| [`zeroize`][c-zeroize] | 1.9.2, November 2026 | Yes, 1.8.1 | No advisory |

- **The audit is old.** It covers the 2020 code of the RustCrypto crates, which has changed several times since.
- **Random nonces**: `XChaCha20Poly1305`, in the `chacha20poly1305` crate, has a 24-byte nonce that can [safely be random][xchacha]. The same draft calls the usual 12 bytes too short for that with long-lived keys, although Rustmail would encrypt few values. XChaCha20 has [no final standard][xchacha-note], only an expired draft.
- **Key format**: these ciphers need exactly 32 bytes. n8n and Gitea accept any text and [hash it quickly][gitea-aes], so a short phrase chosen by an admin could be guessed offline. n8n recommends [`openssl rand -hex 32`][n8n-key].

## Keeping Secrets out of logs and errors

**In types**

- `secrecy` hides the value in `Debug` and can't be serialized [unless asked to][secrecy-docs]. Tested: a structure with a derived `Debug` prints `SecretBox<str>([REDACTED])`. It works with `serde` for reading.
- `zeroize` clears memory after use, but [can't erase copies][zeroize-docs] made by moves or by a growing `String`. The request sent by `reqwest` holds its own copy.
- A type can only protect the value while it is inside. Once placed in an address, a header or a body, it is ordinary text.

**In requests**, tested with `reqwest` 0.13.5:

| Where the Secret is | What `Debug` or the error shows |
| - | - |
| `bearer_auth` and `basic_auth` | `Sensitive` |
| Custom header, such as `X-Api-Key` | The full value |
| Custom header marked with [`set_sensitive`][set-sensitive] | `Sensitive` |
| Query parameter | The full value, in both the normal and the debug text of the error |
| Query parameter, after [`without_url()`][without-url] | Nothing |
| User and password in the address | Removed from the error |

**In what comes back**: an External system can repeat the request in its answer or its error page. No type can catch that. The options, which can be combined:

| Option | Limit |
| - | - |
| Show only the fields an admin chose | The chosen field can contain the Secret |
| Replace known Secret values before showing or storing | Misses encoded forms, such as Base64 for basic authentication. Very short Secrets would hide ordinary text |
| Record only the status, the duration and an error category | Harder to debug |

## Not verified

- **Grafana with a wrong `secret_key`**: whether it starts, and what users see. Its docs also don't describe replacing one `secret_key` by another without a key service. Check: change the value on a test instance.
- **n8n when `~/.n8n/config` is lost and no variable is set**: the code generates a new key, and the docs list a start error for an unreadable key. The full path wasn't run. Check: delete the file on a test instance.
- **Audit of `aws-lc-rs`**: only its README was read. Check: the AWS-LC repository.
- **Docker file permissions**: the behaviour for UID 1000 comes from Docker's docs, not from a test with Rustmail's image. Check: run the image with a Compose secret readable only by root.
- **Windows**: `0600` has no direct equivalent, and n8n [skips the check there][n8n-src]. What protects a key file on Windows wasn't studied.
- **Added crates**: the counts compare a fresh resolution with today's `Cargo.lock`. Check: `cargo tree` once a crate is chosen.

[cfg]: https://github.com/Rustmail/rustmail/blob/main/docs/content/docs/getting-started/configuration.md
[dk-backup]: https://github.com/Rustmail/rustmail/blob/main/docs/content/docs/deployment/docker.md#database-backup
[dk-update]: https://github.com/Rustmail/rustmail/blob/main/docs/content/docs/deployment/docker.md#manual-update
[prod-backup]: https://github.com/Rustmail/rustmail/blob/main/docs/content/docs/deployment/production.md#automated-backups
[i443]: https://github.com/Rustmail/rustmail/issues/443
[owasp-sep]: https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html#separation-of-keys-and-data
[owasp-env]: https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html#key-storage
[n8n-21858]: https://github.com/n8n-io/n8n/security/advisories/GHSA-v4pr-fm98-w9pg
[cyera]: https://www.cyera.com/research-labs/ni8mare-unauthenticated-remote-code-execution-in-n8n-cve-2026-21858
[gitea-59774]: https://github.com/go-gitea/gitea/security/advisories/GHSA-6v53-hr58-556r
[graf-43798]: https://github.com/grafana/grafana/security/advisories/GHSA-8pjx-jj86-j47p
[sq-pragma]: https://www.sqlite.org/pragma.html#pragma_secure_delete
[sq-wal]: https://www.sqlite.org/wal.html#the_wal_file
[moby]: https://github.com/moby/moby/blob/master/api/swagger.yaml
[environ]: https://man7.org/linux/man-pages/man5/proc_pid_environ.5.html
[dk-env]: https://docs.docker.com/compose/how-tos/environment-variables/set-environment-variables/
[dk-secrets]: https://docs.docker.com/compose/how-tos/use-secrets/
[dk-spec]: https://docs.docker.com/reference/compose-file/container-spec/#secrets
[dk-storage]: https://docs.docker.com/engine/storage/
[sd-env]: https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html
[n8n-file]: https://docs.n8n.io/deploy/host-n8n/configure-n8n/basic-configuration#keeping-sensitive-data-in-separate-files
[n8n-key]: https://docs.n8n.io/deploy/host-n8n/configure-n8n/basic-configuration/configuration-examples/set-a-custom-encryption-key
[n8n-rot]: https://docs.n8n.io/deploy/host-n8n/configure-n8n/security/rotate-encryption-keys
[n8n-src]: https://github.com/n8n-io/n8n/blob/a2b5f60265cca62375f4f12c0290e8941a91f804/packages/core/src/instance-settings/instance-settings.ts#L335-L390
[n8n-cbc]: https://github.com/n8n-io/n8n/blob/a2b5f60265cca62375f4f12c0290e8941a91f804/packages/core/src/encryption/aes-256-cbc.ts
[n8n-cipher]: https://github.com/n8n-io/n8n/blob/a2b5f60265cca62375f4f12c0290e8941a91f804/packages/core/src/encryption/cipher.ts
[n8n-blank]: https://github.com/n8n-io/n8n/blob/a2b5f60265cca62375f4f12c0290e8941a91f804/packages/cli/src/credentials/credentials.service.ts#L1965-L2050
[n8n-domains]: https://docs.n8n.io/build/understand-workflows/create-and-edit-credentials#allowed-http-request-domains
[n8n-bypass]: https://github.com/n8n-io/n8n/security/advisories/GHSA-64xh-79j6-r5v8
[n8n-oracle]: https://github.com/n8n-io/n8n/security/advisories/GHSA-3jgj-pgcx-f7g2
[n8n-redirect]: https://github.com/n8n-io/n8n/security/advisories/GHSA-prmc-fg87-r4gh
[n8n-graphql]: https://github.com/n8n-io/n8n/security/advisories/GHSA-9fqj-7wc5-cwhx
[n8n-strapi]: https://github.com/n8n-io/n8n/security/advisories/GHSA-vrv8-j27g-g7cr
[n8n-git]: https://github.com/n8n-io/n8n/security/advisories/GHSA-qmvv-q3c9-wpp7
[n8n-seatable]: https://github.com/n8n-io/n8n/security/advisories/GHSA-crfj-5wv6-8v86
[n8n-llm]: https://github.com/n8n-io/n8n/security/advisories/GHSA-89gh-3pgc-v5h2
[graf-ini]: https://github.com/grafana/grafana/blob/2cf42da84bb74c3831c0b04378cc24f66805f07c/conf/defaults.ini#L543
[graf-enc]: https://grafana.com/docs/grafana/latest/setup-grafana/configure-security/configure-database-encryption/
[graf-conf]: https://grafana.com/docs/grafana/latest/setup-grafana/configure-grafana/#secret_key
[graf-adv]: https://github.com/grafana/grafana/blob/2cf42da84bb74c3831c0b04378cc24f66805f07c/apps/advisor/pkg/app/checks/configchecks/security_config_step.go
[graf-ds]: https://grafana.com/docs/grafana/latest/developer-resources/api-reference/http-api/api-legacy/data_source/
[graf-88960]: https://grafana.com/security/security-advisories/cve-2026-88960/
[graf-12141]: https://grafana.com/security/security-advisories/cve-2025-12141/
[graf-107561]: https://grafana.com/security/security-advisories/cve-2026-107561/
[gitea-sec]: https://github.com/go-gitea/gitea/blob/9689dcae542a6eeac73cf7567e86de3258cbfc9b/modules/setting/security.go#L135-L140
[gitea-inst]: https://github.com/go-gitea/gitea/blob/9689dcae542a6eeac73cf7567e86de3258cbfc9b/routers/install/install.go#L392-L400
[gitea-aes]: https://github.com/go-gitea/gitea/blob/9689dcae542a6eeac73cf7567e86de3258cbfc9b/modules/secret/secret.go
[gitea-skip]: https://github.com/go-gitea/gitea/blob/9689dcae542a6eeac73cf7567e86de3258cbfc9b/models/secret/secret.go#L179-L186
[gitea-16832]: https://github.com/go-gitea/gitea/issues/16832
[ha-sec]: https://www.home-assistant.io/docs/configuration/securing/
[ha-store]: https://github.com/home-assistant/core/blob/1be42ca9bf775efb7202bce3ab6d63b4981a3ae7/homeassistant/config_entries.py#L2292-L2303
[ha-file]: https://github.com/home-assistant/core/blob/1be42ca9bf775efb7202bce3ab6d63b4981a3ae7/homeassistant/util/file.py
[ha-kit]: https://www.home-assistant.io/more-info/backup-emergency-kit/
[vw-file]: https://github.com/dani-garcia/vaultwarden/blob/17e0e81874cb321aa4ee9481767e902cf69d1c19/src/util.rs#L466-L480
[vw-key]: https://github.com/dani-garcia/vaultwarden/blob/17e0e81874cb321aa4ee9481767e902cf69d1c19/src/auth.rs#L79-L98
[vw-backup]: https://github.com/dani-garcia/vaultwarden/wiki/Backing-up-your-vault
[vw-mask]: https://github.com/dani-garcia/vaultwarden/blob/17e0e81874cb321aa4ee9481767e902cf69d1c19/src/config.rs#L60-L61
[airflow]: https://airflow.apache.org/docs/apache-airflow/stable/security/secrets/fernet.html
[aead-aad]: https://docs.rs/aead/0.6.1/aead/struct.Payload.html
[rustsec]: https://github.com/RustSec/advisory-db
[c-chacha]: https://crates.io/crates/chacha20poly1305
[c-aesgcm]: https://crates.io/crates/aes-gcm
[c-siv]: https://crates.io/crates/aes-gcm-siv
[c-aws]: https://crates.io/crates/aws-lc-rs
[c-ring]: https://crates.io/crates/ring
[c-age]: https://crates.io/crates/age
[c-orion]: https://crates.io/crates/orion
[c-secrecy]: https://crates.io/crates/secrecy
[c-zeroize]: https://crates.io/crates/zeroize
[chacha-audit]: https://github.com/RustCrypto/AEADs/blob/master/chacha20poly1305/README.md#security-notes
[aesgcm-audit]: https://github.com/RustCrypto/AEADs/blob/master/aes-gcm/README.md#security-notes
[siv-audit]: https://github.com/RustCrypto/AEADs/blob/master/aes-gcm-siv/README.md#security-warning
[rs-aesgcm]: https://rustsec.org/advisories/RUSTSEC-2023-0096.html
[rs-ring]: https://rustsec.org/advisories/RUSTSEC-2025-0007.html
[aws-readme]: https://github.com/aws/aws-lc-rs/blob/main/README.md
[age-beta]: https://docs.rs/age/0.13.0/age/
[orion-audit]: https://github.com/orion-rs/orion/blob/master/README.md
[secrecy-log]: https://github.com/iqlusioninc/crates/blob/main/secrecy/CHANGELOG.md
[secrecy-docs]: https://docs.rs/secrecy/0.10.3/secrecy/
[zeroize-docs]: https://docs.rs/zeroize/1.9.2/zeroize/#stackheap-zeroing-notes
[xchacha]: https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-xchacha-03
[xchacha-note]: https://docs.rs/chacha20poly1305/0.11.0/chacha20poly1305/
[set-sensitive]: https://docs.rs/http/1.4.0/http/header/struct.HeaderValue.html#method.set_sensitive
[without-url]: https://docs.rs/reqwest/0.13.5/reqwest/struct.Error.html#method.without_url
