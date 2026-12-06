import * as tls from "tls";

export const socket = tls.connect({ host: "example.org", port: 443, minVersion: "TLSv1" });
