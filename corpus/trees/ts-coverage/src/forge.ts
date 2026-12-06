import forge from "node-forge";

export const pair = forge.pki.rsa.generateKeyPair({ bits: 2048 });
export const weak = forge.md.sha1.create();
export const strong = forge.md.sha256.create();
