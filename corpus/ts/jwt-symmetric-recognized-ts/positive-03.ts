import { SignJWT } from "jose";

export const sign = (key: Uint8Array) => new SignJWT({}).setProtectedHeader({ alg: "HS256" }).sign(key);
