import sodium from "libsodium-wrappers";

await sodium.ready;
export const enc = (pk) => sodium.crypto_kem_mlkem768_enc(pk);
