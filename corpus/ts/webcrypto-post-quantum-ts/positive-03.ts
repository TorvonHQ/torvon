export async function sign(key, data) {
  const { subtle } = globalThis.crypto;
  return subtle.sign({ name: "ML-DSA-65" }, key, data);
}
