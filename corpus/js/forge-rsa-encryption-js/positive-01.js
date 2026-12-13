import forge from "node-forge";
export const seal = (publicKey, data) => publicKey.encrypt(data, "RSA-OAEP");
