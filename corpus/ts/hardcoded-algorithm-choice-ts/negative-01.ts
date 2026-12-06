import { createCipheriv } from "crypto";

export const make = (name: string) => createCipheriv(name, key, iv);
