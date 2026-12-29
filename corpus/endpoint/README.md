# Endpoint scan fixtures

`probe/` holds the answers of a server to the probes of one target, replayed by a test double.
`expect_class` is the class the target takes, and `absent_classes` are classes it must not take.
`certificate/` holds the facts read from a chain, such as its key algorithms, public trust and
P-256 result, and `terminator/` the names of a leaf
certificate and response headers with the provider they point to.
No fixture holds a certificate, a key or a signature.

## What the endpoint scan does not measure

- The origin server behind a CDN or proxy that ends the TLS connection.
- The provider of a custom domain that sends none of the recognized response headers.
- Addresses of a name other than the one probed.
- Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.
- Cipher suites, session resumption and client certificate authentication paths.
- STARTTLS and protocols other than TLS.
- The draft group `X25519Kyber768Draft00`.
- A TLS version that a server accepts only with cipher suites outside the offered ECDHE, DHE
  and RSA ones.
- Certificates of the chain are judged only for P-256 CA keys, weak RSA keys, RSA PKCS#1 v1.5
  signatures with MD5 or SHA-1, ECDSA signatures with SHA-1 and the validation verdict, and leaf
  keys such as DSA get no key finding.
- Paths a client may build with certificates the server did not send, and certificates the server
  may hold for other clients.

## Known limits of the chain verdict

- Validity is compared with the clock of the machine that scans; a wrong clock may read as expired.
- The verifier gives one reason for a chain, so a chain with several problems gets one finding.
- Signatures made with RSA-PSS, DSA or the older SHA-1 identifier are not judged.
- An old SHA-1 cross-signed copy of a root that the server still sends is reported.
- An RSA key under 2048 or over 8192 bits on the chain hides `cert-bad-signature`, because the
  verifier rejects correct signatures made with it; from a root of such a size that was not sent, the finding still appears.
- A CA with the same name as a trusted root and another key reads as a bad signature.
- `--ca-file` replaces the system store, and a store filled on demand may lack a public root, so
  a healthy public site can read as untrusted.

## Known limits of the P-256 findings

- Public trust is read from the policy identifiers of the leaf alone. A private CA that copies a
  CA/Browser Forum reserved identifier is taken as public and gets a false alarm.
- No signature is checked. Names and key identifiers link the chain, and without both key
  identifiers the name alone does, which can report the key of a CA that did not sign.
- A signer that was not sent is read from the signature algorithm, which is evidence and not
  proof of its curve.
- A P-256 CA above the issuer is reported even when the server also sent a path without it, such
  as a root beside its cross-signed copy.
