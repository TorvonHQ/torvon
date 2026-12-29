# Quickstart: validate the feature

Expected output: [contracts/output.md](contracts/output.md) and [contracts/findings.md](contracts/findings.md).

## Tests

```bash
cargo test -p torvon-endpoint
cargo test -p torvon-report
cargo test -p torvon-scan --test it scan_endpoint
scripts/check.sh   # before a commit
```

## The chains of the baseline, by hand

Needs OpenSSL and Git Bash or a POSIX shell. Run in an empty directory outside the repository; nothing here is committed.

```bash
export MSYS_NO_PATHCONV=1
printf '[req]\ndistinguished_name=dn\n[dn]\n' > req.cnf
key() { openssl ecparam -name "$2" -genkey -noout -out "$1.key"; }
root() { key "$1" "$2"; openssl req -x509 -new -config req.cnf -key "$1.key" -sha384 -days 30 -subj "/CN=$1" -addext basicConstraints=critical,CA:TRUE -out "$1.pem"; }
sign() { # name issuer extensions hash
  openssl req -new -key "$1.key" -subj "/CN=$1" -out "$1.csr"
  printf '%b\n' "$3" > "$1.ext"
  openssl x509 -req -in "$1.csr" -CA "$2.pem" -CAkey "$2.key" -CAcreateserial "-$4" -days 30 -extfile "$1.ext" -out "$1.pem"
}
CA='basicConstraints=critical,CA:TRUE'
LEAF='subjectAltName=DNS:localhost,IP:127.0.0.1\nextendedKeyUsage=serverAuth'
PUBLIC="$LEAF\ncertificatePolicies=2.23.140.1.2.1"

# A: P-256 leaf and intermediate under a P-384 root
root rootA secp384r1; key intA prime256v1; sign intA rootA "$CA" sha384
key leafA prime256v1; sign leafA intA "$PUBLIC" sha256
# B: P-384 leaf and intermediate under a P-256 root
root rootB prime256v1; key intB secp384r1; sign intB rootB "$CA" sha256
key leafB secp384r1; sign leafB intB "$PUBLIC" sha384
# A without the policy identifier
key leafP prime256v1; sign leafP intA "$LEAF" sha256
```

Serve one chain, then scan it from another terminal:

```bash
openssl s_server -accept 8443 -cert leafA.pem -key leafA.key -cert_chain intA.pem -www
cargo run --bin torvon -- scan endpoint 127.0.0.1:8443 --format text
```

| Served | Scan options | Expected |
|---|---|---|
| `leafA`, `intA` | none | `cert-p256-issuer`, `ca key` HIGH |
| `leafA` alone | none | the same, `seen in a signature` |
| `leafB`, `intB` | none | `cert-p256-upper-ca`, MEDIUM, `seen in a signature` |
| `leafP`, `intA` | `--ca-file rootA.pem` | no new finding, `ecdsa P-256 (issuer), CA not identified as public` |

`--format cbom` output passes `torvon validate`.

## Phase 2, by hand

A weak RSA key, made with `openssl req -x509 -newkey rsa:1024`, and a leaf that a CA signs with `-sha1` (a self-signed one gets no `cert-weak-signature`), each served with `-cipher DEFAULT@SECLEVEL=0`, give `cert-weak-key` and `cert-weak-signature`. A leaf signed with `-days 0`, scanned after it lapses, gives `cert-expired`. `kx-mlkem-not-negotiated` is covered by replayed answers: it needs a server with ML-KEM that prefers X25519.

## Public sites (SC-005)

On five or more public sites with P-256 and P-384 issuers, compare the `ca key` line with `openssl s_client -connect HOST:443 -showcerts`. Tell the maintainer the outcome; put none of it in a spec, a document, a commit or a pull request.
