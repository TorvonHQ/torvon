import { CompactEncrypt } from "jose";

export async function seal(data, key) {
  return new CompactEncrypt(data).setProtectedHeader({ alg: "RSA-OAEP-256", enc: "A256GCM" }).encrypt(key);
}
