import forge from "node-forge";

export const ed = forge.pki.ed25519.generateKeyPair();
export const sign = (privateKey, md) => privateKey.sign(md);
export const seal = (publicKey, data) => publicKey.encrypt(data, "RSA-OAEP");
