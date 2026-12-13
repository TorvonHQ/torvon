import { utils } from "ssh2";
export const View = () => <button onClick={() => utils.generateKeyPairSync("ecdsa")}>run</button>;
