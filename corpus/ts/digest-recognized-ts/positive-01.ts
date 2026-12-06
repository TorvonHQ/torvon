import { createHash } from "crypto";

export const make = () => createHash("sha256");
