import sodium from "libsodium-wrappers";

export const signing = () => sodium.crypto_sign_keypair();
export const boxing = () => sodium.crypto_box_keypair();
export const hybrid = () => sodium.crypto_kem_keypair();
export const kem = () => sodium.crypto_kem_mlkem768_keypair();
