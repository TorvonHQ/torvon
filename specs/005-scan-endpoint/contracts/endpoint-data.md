# Contract: endpoint data files

Embedded in `torvon-endpoint` like rule files, never read from the scanned target or from the working directory. Each entry needs a positive and a negative fixture under `corpus/endpoint/`; the loader tests fail without them.

## `groups.toml`

```toml
[[group]]
name = "X25519MLKEM768"
wire_id = 0x11EC
class = "hybrid-mlkem"        # hybrid-mlkem | pure-mlkem | draft | classical
phase = 1                      # 1 = complete handshake, 2 = first reply
probe = "rustls"               # rustls | first-reply

[browser_default]
groups = ["X25519MLKEM768", "X25519", "secp256r1", "secp384r1"]   # FR-008, in this order
```

All nine groups of FR-007 are listed. `wire_id`s are filled from the IANA TLS Supported Groups registry when the file is written; a test checks each against the registry snapshot kept in the fixtures. A group whose `phase` is above the running version is reported `not-measured`. A group that rustls cannot offer on the client side (research R1, **Verify**) is set to `phase = 2` and `probe = "first-reply"`.

## `taxonomy.toml`

```toml
[[class]]
id = "kx-classical-only"
row = "Classical only"
severity = "high"
phase = 1
fix = "Enable TLS 1.3 and a hybrid ML-KEM key exchange group such as X25519MLKEM768 in the TLS terminator configuration."
note = ""
```

Six rows as in FR-010, plus the findings in `cbom-properties.md`. Rules for the file:

- `fix` is one sentence and is true for every endpoint the row applies to (FR-022): no product names, no versions of a product, no dates.
- No text states a requirement, deadline, fine or timeline (FR-023). `claim-checker` runs on this file.
- The deprecated draft row names the standard group that replaces the draft: `X25519MLKEM768`.
- The pure ML-KEM row carries the note that some deployments require a hybrid group.
- Ordering for "most severe row": critical, high, medium, info; ties keep file order.

## `providers.toml`

```toml
[[provider]]
name = "ExampleCDN"            # fixture name; real entries are written in the data task
kind = "cdn"                   # cdn | reverse-proxy | cloud-load-balancer

  [[provider.evidence]]
  id = "example-issuer"
  source = "issuer"            # issuer | san | header   (header is Phase 2)
  match = "contains"           # contains | suffix | equals
  value = "Example Issuing CA"
```

A provider matches when any evidence rule matches; every matching rule is listed. `header` rules name the header and the value pattern separately. Matching is case-insensitive on sanitised text. No match gives `unknown`. Entries come from public documentation of each provider's issuer and header naming; the file's header comment lists the date and source of each entry.

## Fixtures

`corpus/endpoint/<area>/<case>.toml` holds metadata only:

```toml
# terminator fixture
issuer = "..."
sans = ["..."]
headers = { server = "..." }       # Phase 2
expect = "ExampleCDN"              # or "unknown"
```

```toml
# probe fixture (replayed by a test double of HandshakeProbe)
[answers]
X25519MLKEM768 = "accepted"
X25519 = "accepted"
expect_class = "kx-hybrid-mlkem"
expect_severity = "info"
```

No fixture contains a certificate, a key or a signature. Test certificates exist only in memory during a test run.

## `corpus/README.md` additions

Written in the same step as the first fixture: the endpoint scan does not measure the origin behind a recognized terminator, addresses other than the first, groups not in the probed set, ciphers, session resumption, client-certificate paths, STARTTLS, and in Phase 1 TLS 1.0/1.1, RSA key transport and the draft group.
