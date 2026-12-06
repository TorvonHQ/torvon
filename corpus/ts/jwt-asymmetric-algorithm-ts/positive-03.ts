import { SignJWT } from "jose";

export const sign = (key: CryptoKey) => new SignJWT({}).setProtectedHeader({ alg: "ES256" }).sign(key);
