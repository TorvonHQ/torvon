import { KEYUTIL, KJUR } from "jsrsasign";
export const sig = new KJUR.crypto.Signature({ alg: "SHA256withRSA" });
