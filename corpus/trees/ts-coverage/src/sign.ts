import { createSign, createVerify, publicEncrypt, privateDecrypt, createCipheriv } from "node:crypto";

export const signer = createSign("RSA-SHA256");
export const weak = createVerify("RSA-SHA1");
export const sealed = publicEncrypt(publicKey, payload);
export const opened = privateDecrypt(privateKey, payload);
export const legacy = createCipheriv("des-ede3", key, iv);
export const modern = createCipheriv("aes-256-gcm", key, iv);
