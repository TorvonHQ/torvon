import https from "https";

export const agent = new https.Agent({ ciphers: "HIGH:!aNULL" });
