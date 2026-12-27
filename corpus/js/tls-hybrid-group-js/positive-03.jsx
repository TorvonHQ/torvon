import tls from "node:tls";

export function Server() {
  const server = tls.createServer({ ecdhCurve: "X25519MLKEM768:X25519" });
  return <p>{String(server.listening)}</p>;
}
