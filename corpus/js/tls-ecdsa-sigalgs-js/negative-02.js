import tls from "node:tls";

export const server = tls.createServer({ sigalgs: "mldsa65" });
