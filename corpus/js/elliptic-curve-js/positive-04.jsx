import { createECDH } from "crypto";

export const Maker = () => <button onClick={() => createECDH("secp521r1")}>new</button>;
