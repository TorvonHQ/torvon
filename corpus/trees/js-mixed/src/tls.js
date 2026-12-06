import * as tls from "tls";

export const legacy = () => tls.connect({ host: "example.org", port: 443, minVersion: "TLSv1" });
export const modern = () => tls.connect({ host: "example.org", port: 443, minVersion: "TLSv1.3" });
