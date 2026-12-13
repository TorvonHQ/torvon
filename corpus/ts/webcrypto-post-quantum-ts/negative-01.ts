export async function make() {
  // crypto.subtle.generateKey({ name: "ML-KEM-768" }, true, use);
  const note = "crypto.subtle.encapsulateBits('ML-KEM-768', key)";
  return note;
}
