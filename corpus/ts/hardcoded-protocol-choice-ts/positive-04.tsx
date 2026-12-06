import * as tls from "tls";

export const Probe = () => <b onClick={() => tls.connect({ port: 443, maxVersion: "TLSv1.3" })}>probe</b>;
