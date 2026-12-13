import { ec as EC, eddsa as EdDSA } from "elliptic";
import { hkdf } from "./kdf";

export const next = (input) => hkdf.derive(input);
export const child = (root) => root.derive(0);
export const path = (hdkey) => hdkey.derive("m/0");
