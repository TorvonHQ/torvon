import http from "http";

export const server = http.createServer((_request, response) => response.end());
export const request = http.request("http://example.test");
