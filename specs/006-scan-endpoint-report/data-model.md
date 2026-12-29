# Data model

## Taxonomy class (`taxonomy.toml`)
New fields: `title`, `why` (one sentence), `references` (list of `{label, url}`, may be empty). `id`, `row`, `severity`, `fix` and `note` do not change.

| id | title | why | references |
|---|---|---|---|
| kx-rsa-key-transport | RSA key transport accepted | A connection that uses such a suite gets no forward secrecy and no post-quantum protection. | RFC 9325 |
| kx-classical-only | No probed ML-KEM group accepted | Recorded traffic is exposed to harvest-now-decrypt-later. | FIPS 203 |
| kx-large-client-hello | Large ClientHello dropped | Clients that offer a hybrid group send a large first message and may fail to connect. | draft-ietf-tls-ecdhe-mlkem |
| kx-legacy-protocol | TLS 1.0 or 1.1 accepted | Old protocol versions stay available to any client that asks for them. | RFC 8996 |
| cert-classical-key | Classical certificate key | In a handshake with ephemeral key exchange, the key only authenticates the server. | FIPS 204 |
| kx-hybrid-mlkem | Hybrid ML-KEM accepted | The key exchange of a connection that uses it is designed to resist harvest-now-decrypt-later. | FIPS 203, draft-ietf-tls-ecdhe-mlkem |
| kx-pure-mlkem | Pure ML-KEM accepted | The key exchange of a connection that uses it is designed to resist harvest-now-decrypt-later. | FIPS 203 |
| cert-post-quantum-key | Post-quantum certificate key | The certificate key uses a post-quantum signature algorithm. | FIPS 204, FIPS 205 |

## Report model (`torvon-report`)
- `EndpointView`: `findings` holds every finding in order (`certificate_finding` goes away). Groups carry name, class and answer. `partial` says whether a check did not finish.
- `RunFacts`: tool version, instant, exit code, `--fail-on` word.
- `RuleView`: class data plus the targets it applies to. Built from the views.
- Target order: worst severity, then `host:port` and SNI; measured targets without findings after them; failed targets last.
