import sodium from "libsodium-wrappers";

await sodium.ready;
export const keys = sodium.crypto_kem_keypair();
