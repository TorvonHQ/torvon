import * as crypto from "crypto";

export const back = (key, data) => crypto.publicDecrypt({ key }, data);
