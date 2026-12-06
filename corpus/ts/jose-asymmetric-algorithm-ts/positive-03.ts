import { generateKeyPair } from "jose";

const ALG = "PS" + "256";
export const pair = generateKeyPair(ALG);
