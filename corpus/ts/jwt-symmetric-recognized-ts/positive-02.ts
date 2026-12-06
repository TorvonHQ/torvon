import jwt from "jsonwebtoken";

export const claims = jwt.verify(token, secret, { algorithms: ["HS384", "HS512"] });
