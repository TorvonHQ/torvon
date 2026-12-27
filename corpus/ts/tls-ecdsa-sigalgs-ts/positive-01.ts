import tls from "node:tls";

export const server = tls.createServer({ sigalgs: "rsa_pss_rsae_sha256:ecdsa_secp256r1_sha256" });
