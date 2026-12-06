import { createCipher } from "node:crypto";

export const cipher = (secret) => createCipher("bf-cbc", secret);
