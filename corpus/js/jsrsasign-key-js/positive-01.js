import { KEYUTIL, KJUR } from "jsrsasign";
export const pair = KEYUTIL.generateKeypair("RSA", 2048);
