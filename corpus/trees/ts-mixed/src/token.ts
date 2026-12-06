import jwt from "jsonwebtoken";

export const issue = (key: string) => jwt.sign({ sub: "user" }, key, { algorithm: "RS256" });
