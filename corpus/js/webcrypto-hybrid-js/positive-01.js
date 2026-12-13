export async function make() {
  return crypto.subtle.generateKey({ name: "MLKEM768-X25519" }, true, ["encapsulateKey", "decapsulateKey"]);
}
