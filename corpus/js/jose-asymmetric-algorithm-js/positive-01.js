import { importPKCS8 } from "jose";

export const key = importPKCS8(pem, "RS256");
