import * as tls from "tls";

export type Apply = (server: tls.Server) => void;
export interface Options {
  minVersion: "TLSv1.2";
}
export const reference = tls.createServer;
