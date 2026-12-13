import { privateEncrypt } from "crypto";

export const Maker = () => <button onClick={() => privateEncrypt("key", Buffer.from("x"))}>sign</button>;
