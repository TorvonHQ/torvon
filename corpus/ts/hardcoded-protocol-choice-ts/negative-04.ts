import * as tls from "tls";

export type Version = "TLSv1.2" | "TLSv1.3";
export interface Options {
  minVersion: "TLSv1.3";
}
export const reference = tls.connect;
