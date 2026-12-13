import { randomBytes } from "node:crypto";

// crypto.encapsulate(publicKey) from node:crypto
const note = "node:crypto encapsulate(publicKey)";
export const bytes = randomBytes(16);
