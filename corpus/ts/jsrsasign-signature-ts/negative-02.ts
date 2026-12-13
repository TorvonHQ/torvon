import { KEYUTIL, KJUR } from "jsrsasign";
export const header = { alg: "SHA256withRSA" };
export const md = new KJUR.crypto.MessageDigest({ alg: "sha256" });
