import { createSign } from "crypto";

export const Maker = () => <button onClick={() => createSign("ecdsa-with-SHA1")}>sign</button>;
