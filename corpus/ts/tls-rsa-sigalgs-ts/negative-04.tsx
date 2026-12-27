import tls from "node:tls";

export function Server() {
  const server = tls.createServer({ sigalgs: "ecdsa_secp256r1_sha256" });
  return <p>{String(server.listening)}</p>;
}
