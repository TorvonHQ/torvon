import forge from "node-forge";

export const make = (bits) => forge.pki.rsa.generateKeyPair(bits);
export const other = (size) => forge.pki.rsa.generateKeyPair({ bits: size });
