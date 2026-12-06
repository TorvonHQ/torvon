import { createHmac } from "crypto";

export const make = () => createHmac("sha256", key);
