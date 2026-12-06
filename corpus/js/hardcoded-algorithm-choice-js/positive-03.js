import * as crypto from "crypto";

export const mac = crypto.createHmac("x-vendor-mac", secret);
