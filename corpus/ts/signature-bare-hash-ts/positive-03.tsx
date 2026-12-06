import { sign } from "node:crypto";

export const Button = (props) => <button onClick={() => sign("sha512", props.data, props.key)}>sign</button>;
