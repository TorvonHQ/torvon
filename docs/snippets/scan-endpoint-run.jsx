// A real run of torvon 0.2.1 against torvon.io on 2026-12-31.
// To update it after a release, run the command below from a network without a TLS proxy and
// paste what it prints. The progress lines follow the format of the tool; they were not recorded.
export const scanEndpointRun = {
  command: "torvon scan endpoint torvon.io",
  progress: [
    "reading targets · 0.0s",
    "[1/1] torvon.io:443 · probe 9/13: browser default · 0.1s",
    "[1/1] torvon.io:443 · probe 9/13: browser default · 0.2s",
    "[1/1] torvon.io:443 · probe 9/13: browser default · 0.3s",
  ],
  output: `Torvon Scan 0.2.1 · endpoint · 1 target

── Summary ──
  HOST           KEY EXCHANGE  CERTIFICATE  WORST
  torvon.io:443  hybrid        ecdsa P-256  HIGH

── torvon.io:443 ── HIGH
  Key exchange
    negotiated     X25519MLKEM768
    accepted       X25519MLKEM768, X25519, secp256r1, secp384r1                OK
    RSA transport  not accepted                                                OK
    versions       TLS 1.0 not accepted, TLS 1.1 not accepted,                 OK
                   TLS 1.2 accepted, TLS 1.3 accepted
  Certificate
    key            ecdsa P-256                                                 MEDIUM
    signature      ecdsa-with-sha256
    subject        CN=torvon.io
    issuer         Google Trust Services WE1
    valid          2026-12-06T18:14:07Z to 2027-03-06T19:14:04Z
    sha256         6927689aa328ac1e2503079a2f6bbf6f77d4a1e20edf1f300437548dbcf3cd9a
    chain          valid, 3 certificates
    ca key         P-256, the issuer of the certificate                        HIGH
  Terminator
    provider       matches Cloudflare (cdn), evidence: cloudflare-ray
    note           Run \`torvon scan endpoint\` against the origin address from inside the network, using \`--sni\` for the host name.
  findings         cert-p256-issuer, cert-classical-key, kx-hybrid-mlkem

── Findings ──
  HIGH  cert-p256-issuer  Certificate issued by a P-256 CA
    hosts: torvon.io:443
    why: Several browser vendors have announced the end of trust in public CAs with ECDSA P-256 keys, and a browser that applies it rejects this certificate.
    fix: Ask the CA or the provider that manages the certificate for a new one from a chain with no P-256 CA key, and install it with the intermediates that come with it.
    note: P-384 and RSA CA keys keep these clients connecting but are not post-quantum.
  MEDIUM  cert-classical-key  Classical certificate key
    hosts: torvon.io:443
    why: In a handshake with ephemeral key exchange, the key only authenticates the server.
    fix: Plan to replace the certificate with one that has a post-quantum signature key once the clients and the issuer of this endpoint support it.
  INFORMATIONAL  kx-hybrid-mlkem  Hybrid ML-KEM accepted
    hosts: torvon.io:443
    why: The key exchange of a connection that uses it is designed to resist harvest-now-decrypt-later.
    fix: Keep a hybrid ML-KEM key exchange group enabled in the TLS terminator configuration.

── Not measured ──
  - X25519Kyber768Draft00
  - The origin server behind a CDN or proxy that ends the TLS connection.
  - Addresses of a name other than the one probed.
  - Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.
  - Cipher suites, session resumption and client certificate authentication paths.
  - STARTTLS and protocols other than TLS.
  - Certificate revocation.
  - Certificates of the chain are judged only for P-256 CA keys, weak RSA keys, RSA PKCS#1 v1.5 signatures with MD5 or SHA-1, ECDSA signatures with SHA-1 and the validation verdict, and leaf keys such as DSA get no key finding.
  - Paths a client may build with certificates the server did not send, and certificates the server may hold for other clients.

── Result ──
  1 reached · 0 failed · 1 high, 1 medium, 1 informational   exit 0 (--fail-on none)
Full report: torvon scan endpoint torvon.io --format html,cbom --out report`,
};
