import crypto, { generateKeyPairSync } from "node:crypto";
import { ml_kem768 } from "@noble/post-quantum/ml-kem.js";
import { ml_dsa65 } from "@noble/post-quantum/ml-dsa.js";
import { ml_kem768_x25519 } from "@noble/post-quantum/hybrid.js";

export const kem = generateKeyPairSync("ml-kem-768");
export const dsa = generateKeyPairSync("ml-dsa-65");
export const slh = generateKeyPairSync("slh-dsa-sha2-128s");
export const shared = (publicKey) => crypto.encapsulate(publicKey);
export const nobleKem = ml_kem768.keygen();
export const nobleSign = (msg, secretKey) => ml_dsa65.sign(msg, secretKey);
export const hybrid = (publicKey) => ml_kem768_x25519.encapsulate(publicKey);
export const web = () => crypto.subtle.generateKey({ name: "ML-KEM-768" }, true, ["encapsulateBits"]);
export const webHybrid = () => crypto.subtle.generateKey({ name: "MLKEM768-X25519" }, true, ["encapsulateKey"]);
