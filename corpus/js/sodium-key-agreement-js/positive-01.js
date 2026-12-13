import sodium from "libsodium-wrappers";

await sodium.ready;
export const keys = sodium.crypto_box_keypair();
export const sealed = (m, pk) => sodium.crypto_box_seal(m, pk);
