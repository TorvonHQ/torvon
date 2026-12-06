import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("x-vendor", { hashAlgorithm: "x-vendor-hash" });
