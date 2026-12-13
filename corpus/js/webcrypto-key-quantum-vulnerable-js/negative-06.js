export async function other(api, key, d, params) {
  await api.generateKey("Ed25519", true, []);
  await crypto.subtle.exportKey("spki", key);
  await crypto.subtle.digest("SHA-256", d);
  await crypto.subtle.importKey("raw", d, "AES-GCM", true, []);
  return crypto.subtle.sign(params, key, d);
}
