import { ec as EC, eddsa as EdDSA } from "elliptic";
import jwt from "jsonwebtoken";

export const token = (payload, secret) => jwt.sign(payload, secret);
export const web = (key, data) => crypto.subtle.sign("RSASSA-PKCS1-v1_5", key, data);
