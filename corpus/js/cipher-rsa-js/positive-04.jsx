import { publicEncrypt } from "crypto";

export const Maker = () => <button onClick={() => publicEncrypt("key", Buffer.from("x"))}>seal</button>;
