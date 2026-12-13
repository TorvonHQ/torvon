import forge from "node-forge";
import jwt from "jsonwebtoken";

export const token = (payload, secret) => jwt.sign(payload, secret);
export const ed = (options) => forge.pki.ed25519.sign(options);
export const web = (key, data) => crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, key, data);
