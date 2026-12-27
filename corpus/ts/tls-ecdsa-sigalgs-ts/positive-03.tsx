import tls from "node:tls";

export function Server() {
  const server = tls.createServer({ sigalgs: "rsa_pss_rsae_sha256:ecdsa_secp256r1_sha256" });
  return <p>{String(server.listening)}</p>;
}
