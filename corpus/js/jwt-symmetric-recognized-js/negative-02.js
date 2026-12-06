import jwt from "jsonwebtoken";

// jwt.sign({}, secret, { algorithm: "HS256" });
/* jwt.sign({}, secret, { algorithm: "HS384" }); */
const note = 'jwt.sign({}, secret, { algorithm: "HS256" })';
const text = `jwt.sign({}, secret, { algorithm: "HS256" })`;
export const keep = jwt;
