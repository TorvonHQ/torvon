import { createSign } from "crypto";

export const weak = createSign("RSA-SHA1");
export const table = { sha256: "RSA-SHA256" };
