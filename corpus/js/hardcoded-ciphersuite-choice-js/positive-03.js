import * as tls from "tls";

export const server = tls.createServer({ ciphers: ["TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384"] });
