import * as crypto from "crypto";

export const open = (key, data) => crypto.privateDecrypt({ key }, data);
