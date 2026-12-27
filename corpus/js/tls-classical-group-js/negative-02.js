import tls from "node:tls";

export const server = tls.createServer({ ecdhCurve: "auto" });
