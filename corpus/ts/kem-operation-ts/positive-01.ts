import crypto from "node:crypto";

export function share(publicKey) {
  return crypto.encapsulate(publicKey);
}
