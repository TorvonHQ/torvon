import nacl from "tweetnacl";
import jwt from "jsonwebtoken";

export const token = (payload, secret) => jwt.sign(payload, secret);
export const box = (m, n, k) => nacl.secretbox(m, n, k);
const subtle = crypto.subtle;
export const web = (key, data) => subtle.sign("Ed25519", key, data);
