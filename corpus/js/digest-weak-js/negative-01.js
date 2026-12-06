import { createHash } from "crypto";

export const digest = (data) => createHash("sha256").update(data).digest("hex");
