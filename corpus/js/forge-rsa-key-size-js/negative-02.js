import forge from "node-forge";

// forge.pki.rsa.generateKeyPair(2048);
/* forge.pki.rsa.generateKeyPair({ bits: 2048 }); */
const note = 'forge.pki.rsa.generateKeyPair(2048)';
const text = `forge.pki.rsa.generateKeyPair({ bits: 2048 })`;
export const keep = forge;
