import * as tls from "tls";

export type Version = "TLSv1" | "TLSv1.1";
export interface Options {
  minVersion: "TLSv1";
}
export const reference = tls.connect;
