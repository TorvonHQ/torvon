import nacl from "tweetnacl";
export const sealed = (m, n, k) => nacl.secretbox(m, n, k);
export const opened = (b, n, k) => nacl.secretbox.open(b, n, k);
export const hash = (m) => nacl.hash(m);
const webcrypto = crypto.subtle;
export const web = (key, data) => webcrypto.encrypt({ name: "RSA-OAEP" }, key, data);
