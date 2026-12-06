import { createHmac } from "crypto";

export const make = () => createHmac("md5", key);
