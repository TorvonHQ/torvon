import { createVerify } from "crypto";

export const Checker = () => <button onClick={() => createVerify("ecdsa-with-SHA256")}>check</button>;
