const choices = [{ name: "ECDSA", label: "Curve signature" }, { name: "X25519", label: "Exchange" }];

export const Picker = () => <ul className="text-subtle">{choices.map((c) => <li key={c.name}>{c.label}</li>)}</ul>;
