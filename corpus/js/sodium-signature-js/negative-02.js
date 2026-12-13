import sodium from "libsodium-wrappers";

await sodium.ready;
export const sealed = (m, n, k) => sodium.crypto_secretbox_easy(m, n, k);
export const tag = (m, k) => sodium.crypto_auth(m, k);
