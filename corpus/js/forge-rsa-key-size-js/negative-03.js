const forge = { generateKeyPair: (bits) => bits };
export const local = forge.generateKeyPair(2048);
