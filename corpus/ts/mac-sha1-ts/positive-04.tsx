import { createHmac } from "crypto";

export const Maker = () => <button onClick={() => createHmac("sha1", key)}>go</button>;
