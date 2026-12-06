import { createHash } from "crypto";

export const digest = (data: string) => createHash("md5").update(data).digest("hex");
