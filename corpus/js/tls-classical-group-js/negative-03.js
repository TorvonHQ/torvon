import tls from "node:tls";

// tls.createServer({ ecdhCurve: "P-256:X25519" });
export const hint = "ecdhCurve: P-256:X25519";
export const server = tls.createServer({});
