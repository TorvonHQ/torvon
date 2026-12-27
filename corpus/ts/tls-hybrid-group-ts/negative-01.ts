import tls from "node:tls";

export const server = tls.createServer({ ecdhCurve: "P-256:X25519" });
