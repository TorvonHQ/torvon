import { jwtVerify } from "jose";
import { generateKeyPair } from "node:crypto";

export async function setup(token, key) {
  const pair = generateKeyPair("rsa", { modulusLength: 2048 }, () => {});
  const wrapping = await crypto.subtle.generateKey({ name: "RSA-OAEP", hash: "SHA-256" }, true, ["wrapKey"]);
  return [pair, wrapping, await jwtVerify(token, key)];
}
