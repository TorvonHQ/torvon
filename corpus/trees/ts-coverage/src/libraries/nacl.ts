import nacl from "tweetnacl";

export const signing = nacl.sign.keyPair();
export const boxing = nacl.box.keyPair();
