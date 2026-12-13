import forge from "node-forge";
export function issue(cert, keys) {
  cert.publicKey = keys.publicKey;
  cert.sign(keys.privateKey, forge.md.sha256.create());
  return cert;
}
