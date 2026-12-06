import { SignJWT } from "jose";

export const sign = (key) => new SignJWT({}).setProtectedHeader({ alg: "ES256" }).sign(key);
