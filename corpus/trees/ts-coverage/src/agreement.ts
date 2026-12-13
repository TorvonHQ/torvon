import { privateEncrypt, publicDecrypt } from "node:crypto";

export const bits = (privateKey, publicKey) =>
  crypto.subtle.deriveBits({ name: "ECDH", public: publicKey }, privateKey, 256);
export const sealed = (publicKey, data) => crypto.subtle.encrypt({ name: "RSA-OAEP" }, publicKey, data);
export const signed = (key, data) => privateEncrypt(key, data);
export const back = (key, data) => publicDecrypt(key, data);
