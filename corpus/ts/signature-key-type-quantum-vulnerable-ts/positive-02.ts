import crypto from "crypto";

export const check = (signer: any, key: Buffer) => signer.verify("RSA-SHA256", key);
