import forge from "node-forge";

export const make = (bits: number) => forge.pki.rsa.generateKeyPair(bits);
export const other = (size: number) => forge.pki.rsa.generateKeyPair({ bits: size });
