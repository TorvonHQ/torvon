import crypto from "crypto";

export const check = (checksum, file) => checksum.verify("sha512", file);
