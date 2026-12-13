import { SignJWT, importSPKI } from "jose";

export async function sign(key, spki) {
  await importSPKI(spki, "RS256");
  return new SignJWT({ sub: "user" }).setProtectedHeader({ alg: "ES256" }).sign(key);
}
