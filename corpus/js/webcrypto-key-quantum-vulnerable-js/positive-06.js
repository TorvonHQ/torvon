export async function shared(key, publicKey) {
  const { subtle } = globalThis.crypto;
  return subtle.deriveKey({ name: "ECDH", public: publicKey }, key, { name: "AES-GCM", length: 256 }, false, ["encrypt"]);
}
