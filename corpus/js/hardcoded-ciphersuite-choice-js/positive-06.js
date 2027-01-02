import https from "node:https";

export const server = https.createServer({ ciphers: "ECDHE-RSA-AES128-GCM-SHA256" });
