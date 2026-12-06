import { createSign } from "crypto";

export const signer = createSign("RSA-SHA256");
export const table = { sha1: "RSA-SHA1" };
