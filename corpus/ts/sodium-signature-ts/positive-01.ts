import sodium from "libsodium-wrappers";

await sodium.ready;
export const keys = sodium.crypto_sign_keypair();
