import tls from "node:tls";

export function Server() {
  const server = tls.createServer({ ecdhCurve: "P-256:X25519" });
  return <p>{String(server.listening)}</p>;
}
