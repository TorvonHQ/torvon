import { EncryptJWT } from "jose";

export async function token(key) {
  return new EncryptJWT({ sub: "user" }).setProtectedHeader({ alg: "ECDH-ES+A256KW", enc: "A256GCM" }).encrypt(key);
}
