import { KEYUTIL, KJUR } from "jsrsasign";
export const key = KEYUTIL.getKey(pem);
export const other = KEYUTIL.generateKeypair("DSA", 1024);
