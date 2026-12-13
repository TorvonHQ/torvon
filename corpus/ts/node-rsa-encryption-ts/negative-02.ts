import NodeRSA from "node-rsa";
import CryptoJS from "crypto-js";

export const a = (data, key) => CryptoJS.AES.encrypt(data, key);
export const b = (key, data) => key.encryptPrivate(data);
export const c = (key, data) => key.decryptPublic(data);
const AES = CryptoJS.AES;
export const d = (data, key) => AES.encrypt(data, key);
export const web = (key, data) => globalThis.crypto.subtle.decrypt({ name: "RSA-OAEP" }, key, data);
