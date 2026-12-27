import tls from "node:tls";

// tls.createServer({ sigalgs: "rsa_pss_rsae_sha256:ecdsa_secp256r1_sha256" });
export const hint = "sigalgs: rsa_pss_rsae_sha256:ecdsa_secp256r1_sha256";
export const server = tls.createServer({});
