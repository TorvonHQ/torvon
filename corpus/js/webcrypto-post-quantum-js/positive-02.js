export async function share(publicKey) {
  return crypto.subtle.encapsulateBits("ML-KEM-1024", publicKey);
}
