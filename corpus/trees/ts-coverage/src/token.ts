import jwt from "jsonwebtoken";
import { importSPKI } from "jose";

export const rs = jwt.sign({}, privateKey, { algorithm: "RS256" });
export const hs = jwt.sign({}, secret, { algorithm: "HS256" });
export const key = importSPKI(spki, "ES256");
