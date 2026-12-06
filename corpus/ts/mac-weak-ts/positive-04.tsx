import { createHmac } from "crypto";

export const Maker = () => <button onClick={() => createHmac("md5", key)}>go</button>;
