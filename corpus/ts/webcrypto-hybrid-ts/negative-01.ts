export async function make() {
  // crypto.subtle.generateKey({ name: "MLKEM768-X25519" }, true, use);
  const note = "crypto.subtle.encapsulateKey('MLKEM768-P256', key)";
  return note;
}
