import jwt from "jsonwebtoken";

export type Algorithm = "RS256" | "ES256";
export const reference = jwt.sign;
