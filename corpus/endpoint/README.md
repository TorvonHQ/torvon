# Endpoint scan fixtures

`probe/` holds the answers of a server to the probes of one target, replayed by a test double.
`expect_class` is the class the target takes, and `absent_classes` are classes it must not take.
`certificate/` holds the key algorithms of a chain, and `terminator/` the names of a leaf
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
