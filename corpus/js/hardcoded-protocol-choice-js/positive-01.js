import * as tls from "tls";

export const socket = tls.connect({ port: 443, minVersion: "TLSv1.2" });
