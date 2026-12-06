import { createServer } from "tls";

export const server = createServer({ maxVersion: "TLSv1.1" });
