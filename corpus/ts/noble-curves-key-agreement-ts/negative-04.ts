// The library is not imported in this file.
export const shared = (sk, pk) => x25519.getSharedSecret(sk, pk);
