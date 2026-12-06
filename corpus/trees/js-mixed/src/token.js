import jwt from "jsonwebtoken";

export const issue = (key) => jwt.sign({ sub: "user" }, key, { algorithm: "RS256" });
