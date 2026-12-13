export async function load(data) {
  const signing = await crypto.subtle.generateKey("Ed25519", true, ["sign", "verify"]);
  const agreeing = await crypto.subtle.importKey("raw", data, "X25519", true, []);
  return [signing, agreeing];
}
