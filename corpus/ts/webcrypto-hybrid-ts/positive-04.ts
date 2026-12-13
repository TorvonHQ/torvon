export async function restore(wrapped, wrappingKey) {
  return crypto.subtle.unwrapKey("pkcs8", wrapped, wrappingKey, "AES-KW", "MLKEM768-X25519", false, ["decapsulateBits"]);
}
