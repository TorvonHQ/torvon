import tls from "node:tls";

export const server = tls.createServer({ sigalgs: "ECDSA+SHA384:RSA-PSS+SHA256" });
