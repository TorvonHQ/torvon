import crypto from "crypto";

export const check = (signer, key) => signer.verify("RSA-SHA256", key);
