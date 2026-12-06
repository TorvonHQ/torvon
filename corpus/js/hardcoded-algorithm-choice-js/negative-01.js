import { createCipheriv } from "crypto";

export const make = (name) => createCipheriv(name, key, iv);
