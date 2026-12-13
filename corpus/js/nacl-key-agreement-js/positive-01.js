import nacl from "tweetnacl";
export const keys = nacl.box.keyPair();
export const shared = (pk, sk) => nacl.box.before(pk, sk);
