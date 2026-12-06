const KDF = "PBKDF2";

export const derive = (material: CryptoKey, salt: Uint8Array) =>
  crypto.subtle.deriveBits({ name: KDF, salt, iterations: 600000, hash: "SHA-512" }, material, 256);
