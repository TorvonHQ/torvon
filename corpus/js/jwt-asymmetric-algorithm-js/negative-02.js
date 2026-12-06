import jwt from "jsonwebtoken";

export const make = (algorithm) => jwt.sign({}, key, { algorithm });
export const other = (name) => jwt.sign({}, key, { algorithm: name });
