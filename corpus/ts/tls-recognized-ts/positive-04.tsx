import * as tls from "tls";

export const Maker = () => <button onClick={() => tls.createSecureContext({})}>open</button>;
