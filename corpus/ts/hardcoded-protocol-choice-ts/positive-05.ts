import https from "node:https";

export const request = https.request({ host: "example.test", maxVersion: "TLSv1.3" });
