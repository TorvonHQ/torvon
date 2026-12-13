export async function make() {
  const a = await self.crypto.subtle.generateKey({ name: "Ed448" }, true, ["sign"]);
  const b = await self.crypto.subtle.generateKey({ name: "X448" }, true, ["deriveBits"]);
  return [a, b];
}
