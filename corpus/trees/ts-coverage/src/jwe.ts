import { CompactEncrypt, EncryptJWT } from "jose";

export const wrapped = (data, key) =>
  new CompactEncrypt(data).setProtectedHeader({ alg: "RSA-OAEP-256", enc: "A256GCM" }).encrypt(key);
export const agreed = (key) =>
  new EncryptJWT({}).setProtectedHeader({ alg: "ECDH-ES+A256KW", enc: "A256GCM" }).encrypt(key);
