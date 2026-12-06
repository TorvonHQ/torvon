import jwt from "jsonwebtoken";

export const token = jwt.sign({ sub: "1" }, key, { algorithm: "RS256" });
