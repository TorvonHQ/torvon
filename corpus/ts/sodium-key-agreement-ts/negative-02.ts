import sodium from "libsodium-wrappers";

await sodium.ready;
export const sealed = (m, n, k) => sodium.crypto_secretbox_easy(m, n, k);
export const point = (n, p) => sodium.crypto_scalarmult_ed25519(n, p);
export const r = (n, p) => sodium.crypto_scalarmult_ristretto255(n, p);
