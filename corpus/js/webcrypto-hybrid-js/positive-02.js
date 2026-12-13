export async function share(publicKey) {
  return crypto.subtle.encapsulateKey("MLKEM1024-P384", publicKey, "AES-GCM", true, ["encrypt"]);
}
