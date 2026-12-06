import { generateKeyPair } from "node:crypto";

const KIND = "ed25519";

generateKeyPair(KIND, {}, (error, publicKey, privateKey) => {
  if (error) throw error;
  console.log(typeof publicKey, typeof privateKey);
});
