import { createHmac } from "crypto";

export const make = () => createHmac("sha1", key);
