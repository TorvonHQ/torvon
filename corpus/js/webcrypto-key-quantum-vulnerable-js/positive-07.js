const HASH = "SHA-256";

export async function seal(key, data) {
  return window.crypto.subtle.encrypt({ name: "RSA-OAEP", hash: HASH }, key, data);
}
