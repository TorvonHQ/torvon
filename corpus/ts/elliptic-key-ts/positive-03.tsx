import { ec as EC, eddsa as EdDSA } from "elliptic";
export const View = () => <button onClick={() => new EC("p384")}>run</button>;
