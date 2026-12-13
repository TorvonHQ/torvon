export async function restore(wrapped, wrappingKey) {
  return crypto.subtle.unwrapKey("pkcs8", wrapped, wrappingKey, "AES-KW", "ML-DSA-65", false, ["sign"]);
}
