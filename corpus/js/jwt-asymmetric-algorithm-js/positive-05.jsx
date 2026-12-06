import jwt from "jsonwebtoken";

export const Login = () => <a onClick={() => jwt.sign({}, key, { algorithm: "RS384" })}>in</a>;
