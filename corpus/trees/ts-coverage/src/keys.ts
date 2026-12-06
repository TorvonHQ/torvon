import { generateKeyPairSync, createECDH, createDiffieHellman, createDiffieHellmanGroup } from "node:crypto";

export const rsa = generateKeyPairSync("rsa", { modulusLength: 2048 });
export const ec = generateKeyPairSync("ec", { namedCurve: "P-256" });
export const ecdh = createECDH("secp384r1");
export const dh = createDiffieHellman(2048);
export const group = createDiffieHellmanGroup("modp14");
