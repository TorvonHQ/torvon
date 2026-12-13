export async function shared(key, pub) {
  return crypto.subtle.deriveBits({ name: "ECDH", public: pub }, key, 256);
}
