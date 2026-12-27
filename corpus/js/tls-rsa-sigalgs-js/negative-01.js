import tls from "node:tls";

export const server = tls.createServer({ sigalgs: "ecdsa_secp256r1_sha256" });
