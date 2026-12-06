import { importPKCS8 } from "jose";

export const key = importPKCS8(pem, "HS256");
export const other = importPKCS8(pem, name);
