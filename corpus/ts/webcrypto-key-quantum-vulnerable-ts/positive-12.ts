const ALG = "X25519";

export async function exchange(key, wrapping) {
  const pair = await crypto.subtle.generateKey(ALG, true, ["deriveBits"]);
  const wrapped = await crypto.subtle.wrapKey("raw", key, wrapping, "RSA-OAEP");
  return [pair, wrapped];
}
