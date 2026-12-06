import http2 from "http2";

export const server = http2.createSecureServer({ ciphers: "ECDHE-RSA-AES128-GCM-SHA256" });
