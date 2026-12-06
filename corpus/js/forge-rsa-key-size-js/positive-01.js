import forge from "node-forge";

export const pair = forge.pki.rsa.generateKeyPair(1024);
