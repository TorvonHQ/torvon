import * as tls from "tls";

export const server = tls.createServer({ ciphers: "ECDHE-RSA-AES128-GCM-SHA256" });
