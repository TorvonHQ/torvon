import * as openpgp from "openpgp";
export const View = () => <button onClick={() => openpgp.generateKey({ type: "ecc", userIDs })}>run</button>;
