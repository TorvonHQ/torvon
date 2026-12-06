import * as tls from "tls";

export const a = tls.connect({ port: 443, minVersion: "TLSv1.2" });
export const b = tls.connect({ port: 443, minVersion: "TLSv1.3" });
