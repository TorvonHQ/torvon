export async function make() {
  const pq = await crypto.subtle.generateKey({ name: "ML-KEM-768" }, true, ["encapsulateBits"]);
  const classic = await crypto.subtle.generateKey({ name: "X25519" }, true, ["deriveBits"]);
  return [pq, classic];
}
