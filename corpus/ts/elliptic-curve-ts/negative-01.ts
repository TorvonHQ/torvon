const crypto = require("crypto");

type Curve = { namedCurve: "P-256" };
export const options = { namedCurves: ["P-256"], curve: "P-256" };
export const names = crypto.getCurves;
