import * as tls from "tls";

export interface Options {
  ciphers: "HIGH";
}
export type Suite = "TLS_AES_128_GCM_SHA256";
export const reference = tls.createServer;
