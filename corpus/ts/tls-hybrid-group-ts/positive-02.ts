import tls from "node:tls";

export const server = tls.createServer({ ecdhCurve: "P-384:SecP384r1MLKEM1024" });
