import sodium from "libsodium-wrappers";

await sodium.ready;
export const enc = (pk) => sodium.crypto_kem_enc(pk);
export const dec = (ct, sk) => sodium.crypto_kem_dec(ct, sk);
