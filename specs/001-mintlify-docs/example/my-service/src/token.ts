import jwt from "jsonwebtoken";

/** Signs the access token of a customer. */
export function issueToken(customer: string, key: string): string {
  return jwt.sign({ sub: customer }, key, { algorithm: "RS256", expiresIn: "15m" });
}
