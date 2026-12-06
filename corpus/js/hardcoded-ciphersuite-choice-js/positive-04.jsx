import * as tls from "tls";

export const Probe = () => <b onClick={() => tls.connect({ port: 443, ciphers: "HIGH" })}>probe</b>;
