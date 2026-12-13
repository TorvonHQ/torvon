import NodeRSA from "node-rsa";
import jwt from "jsonwebtoken";

export const token = (payload, secret) => jwt.sign(payload, secret);
export const web = (key, data) => crypto.subtle.verify("RSASSA-PKCS1-v1_5", key, sig, data);
