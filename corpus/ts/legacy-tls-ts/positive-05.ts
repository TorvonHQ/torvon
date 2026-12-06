import * as tls from "tls";

const FLOOR = "TLSv1";
export const socket = tls.connect({ port: 443, minVersion: FLOOR });
