import forge from "node-forge";
export const keys = forge.pki.rsa.generateKeyPair({ bits: 3072 });
export const sum = forge.md.sha256.create();
