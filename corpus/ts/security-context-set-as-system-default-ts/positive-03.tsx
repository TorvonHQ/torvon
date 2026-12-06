import * as tls from "tls";

export const Apply = () => <b onClick={() => { tls.DEFAULT_MAX_VERSION = "TLSv1.3"; }}>apply</b>;
