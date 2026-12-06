const forge = { generateKeyPair: (bits: number) => bits };
export const local = forge.generateKeyPair(2048);
