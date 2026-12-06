import { createHash } from "crypto";

export const digest = (data) => createHash("md5").update(data).digest("hex");
