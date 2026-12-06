import jwt from "jsonwebtoken";

const ALG = "PS" + "256";
export const token = jwt.sign({}, key, { algorithm: ALG });
