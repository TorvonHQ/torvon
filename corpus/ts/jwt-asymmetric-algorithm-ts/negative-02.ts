import jwt from "jsonwebtoken";

export const make = (algorithm: jwt.Algorithm) => jwt.sign({}, key, { algorithm });
export const other = (name: string) => jwt.sign({}, key, { algorithm: name });
