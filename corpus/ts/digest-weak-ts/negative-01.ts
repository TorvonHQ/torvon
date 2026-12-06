import { createHash } from "crypto";

export const digest = (data: string) => createHash("sha256").update(data).digest("hex");
