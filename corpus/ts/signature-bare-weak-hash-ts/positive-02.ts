import crypto from "crypto";

export const check = (checksum: any, file: Buffer) => checksum.verify("sha1", file);
