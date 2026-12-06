import jwt from "jsonwebtoken";

export const token = jwt.sign({}, key, { algorithm: "ES256K" });
