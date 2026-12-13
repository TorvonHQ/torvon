import { KEYUTIL, KJUR } from "jsrsasign";

export const pair = KEYUTIL.generateKeypair("EC", "secp256r1");
export const signer = new KJUR.crypto.Signature({ alg: "SHA256withRSA" });
