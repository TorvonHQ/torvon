import nacl from "tweetnacl";
export const keys = nacl.sign.keyPair();
export const signed = (m, sk) => nacl.sign(m, sk);
