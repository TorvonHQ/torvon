import { SignJWT } from "jose";

export const sign = (key) => new SignJWT({}).setProtectedHeader({ alg: "HS256" }).sign(key);
