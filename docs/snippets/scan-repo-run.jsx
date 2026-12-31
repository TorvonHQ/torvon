// A real run of torvon 0.2.1 on specs/001-mintlify-docs/example/my-service.
// To update it after a release, run the command below in that example folder and paste what it prints.
export const scanRepoRun = {
  command: "torvon scan repo ./my-service",
  progress: [
    "[1/3] Finding files · 0.0s",
    "[2/3] Preparing rules · java, 1 of 2 · 0.1s",
    "[2/3] Preparing rules · java, 1 of 2 · 0.2s",
    "[2/3] Preparing rules · java, 1 of 2 · 0.4s",
    "[2/3] Preparing rules · ts, 2 of 2 · 0.5s",
    "[2/3] Preparing rules · ts, 2 of 2 · 0.9s",
    "[2/3] Preparing rules · ts, 2 of 2 · 1.3s",
    "[2/3] Preparing rules · ts, 2 of 2 · 1.7s",
    "[2/3] Preparing rules · ts, 2 of 2 · 2.2s",
  ],
  output: `Torvon Scan 0.2.1 · repo · 4 source files (java 2, ts 2)

── Summary ──
  ALGORITHM            QUANTUM-VULNERABLE  CODE  TESTS  WORST
  ECDH                 key exchange           1      0  HIGH
  RS256                signature              1      0  HIGH
  RSA/ECB/OAEPPadding  encryption             1      0  HIGH
  MD5                  -                      1      0  MEDIUM

── Findings in code ──

  HIGH  Quantum-vulnerable RSA encryption  (cipher-rsa-java)
    RSA/ECB/OAEPPadding  src/main/java/pay/PartnerChannel.java:10
    fix: A key establishment that a sufficiently large quantum computer could break is in
         use. Plan a move to a post-quantum key establishment.

  HIGH  Quantum-vulnerable key agreement  (key-agreement-java)
    ECDH  src/main/java/pay/SessionKeys.java:11
    fix: A key establishment that a sufficiently large quantum computer could break is in
         use. Plan a move to a post-quantum key establishment.

  HIGH  Quantum-vulnerable token signature algorithm  (jwt-asymmetric-algorithm-ts)
    RS256  src/token.ts:5
    fix: A signature scheme that a sufficiently large quantum computer could forge is in
         use. Plan a move to a post-quantum signature.

  MEDIUM  Weak hash algorithm  (digest-weak-ts)
    MD5  src/etag.ts:5
    fix: A weak hash is in use (MD2, MD4, MD5 or SHA-1). Use a SHA-2 or SHA-3 hash. Rated
         medium because a plain digest may be a checksum or a cache key; a weak hash
         inside a signature is reported by a signature rule at high.

── Not measured ──
  - Source code in languages other than Java, C#, TypeScript and JavaScript, including Go
    and Python.
  - Cryptography reached through wrappers, aliases, reflection, strings built at run time
    or values the scan cannot resolve.
  - Committed key, keystore and certificate files.
  - 20 more limits, listed by --format html

── Result ──
  3 quantum-vulnerable: 3 in code, 0 in tests
  3 high, 1 medium   exit 0 (--fail-on none)
Full report: torvon scan repo ./my-service --format html,cbom --out report`,
};
