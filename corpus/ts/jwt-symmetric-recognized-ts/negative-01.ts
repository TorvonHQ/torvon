import jwt from "jsonwebtoken";

export const token = jwt.sign({ sub: "1" }, key, { algorithm: "RS256" });
export const other = (name: string) => jwt.sign({}, secret, { algorithm: name });
