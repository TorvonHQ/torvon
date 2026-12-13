import forge from "node-forge";
import CryptoJS from "crypto-js";

export const a = (data, key) => CryptoJS.AES.encrypt(data, key);
export const b = (cipher, data) => cipher.decrypt(data);
export const c = (data) => forge.aes.encrypt(data);
export const web = (key, data) => window.crypto.subtle.encrypt({ name: "RSA-OAEP" }, key, data);
