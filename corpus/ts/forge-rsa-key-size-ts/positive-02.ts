import forge from "node-forge";

export const pair = forge.pki.rsa.generateKeyPair({ bits: 2048, e: 0x10001 });
