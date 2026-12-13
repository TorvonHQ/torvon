import { webcrypto } from "node:crypto";

export const keys = webcrypto.subtle.generateKey(
  { name: "RSA-PSS", modulusLength: 3072, publicExponent: new Uint8Array([1, 0, 1]), hash: "SHA-256" },
  true,
  ["sign", "verify"],
);
