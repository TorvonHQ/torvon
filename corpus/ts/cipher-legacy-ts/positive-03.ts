import { createCipher } from "node:crypto";

export const cipher = (secret: string) => createCipher("bf-cbc", secret);
