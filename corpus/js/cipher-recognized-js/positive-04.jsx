import { createCipheriv } from "crypto";

export const Maker = () => <button onClick={() => createCipheriv("aes-192-ctr", Buffer.alloc(24), Buffer.alloc(16))}>seal</button>;
