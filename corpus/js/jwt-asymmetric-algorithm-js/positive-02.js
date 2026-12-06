import jwt from "jsonwebtoken";

export const claims = jwt.verify(token, key, { algorithms: ["ES384", "HS256"] });
