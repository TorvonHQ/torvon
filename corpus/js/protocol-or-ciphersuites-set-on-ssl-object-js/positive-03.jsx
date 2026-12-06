import * as tls from "tls";

export const Apply = ({ server }) => <b onClick={() => server.setSecureContext({ maxVersion: "TLSv1.3" })}>apply</b>;
