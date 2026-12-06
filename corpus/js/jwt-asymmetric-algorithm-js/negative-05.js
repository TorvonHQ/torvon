import jwt from "jsonwebtoken";

export const reference = jwt.sign;
export const Algorithm = ["RS256", "ES256"];
