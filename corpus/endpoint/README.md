# Endpoint scan fixtures

`probe/` holds the answers of a server to the probes of one target, replayed by a test double.
`expect_class` is the class the target takes, and `absent_classes` are classes it must not take.
`certificate/` holds the key algorithms of a chain, and `terminator/` the names of a leaf
certificate with the provider they point to.
No fixture holds a certificate, a key or a signature.

## What the endpoint scan does not measure

- The origin server behind a CDN or proxy that ends the TLS connection.
- The provider of a custom domain: only default provider domains are recognized.
- Addresses of a name other than the one probed.
- Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.
- Cipher suites, session resumption and client certificate authentication paths.
- STARTTLS and protocols other than TLS.
- In the first release: TLS 1.0 and 1.1, whether TLS 1.2 is accepted, TLS 1.2 RSA key transport and
  the draft group `X25519Kyber768Draft00`.
