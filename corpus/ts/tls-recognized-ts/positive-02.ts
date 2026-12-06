import https from "node:https";

export const server = https.createServer({}, (_request, response) => response.end());
