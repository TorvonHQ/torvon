import * as crypto from "crypto";

export const open = (key: string, data: Buffer) => crypto.privateDecrypt({ key }, data);
