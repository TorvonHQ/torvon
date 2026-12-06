# Contract: claims the docs must not make

Match is case-insensitive, with word boundaries, over every file in `docs/`.

Forbidden:
- Names of laws, regulations and compliance regimes (for example: GDPR, HIPAA, PCI, DORA, NIS2, FIPS) and the phrase "compliance with".
- Words that set time or money: "deadline", "by 20[0-9][0-9]", "within [0-9]+ years", "years until", `\bfines?\b`, "penalty", "penalties", "Q-Day".
- Statements that a run makes a repository safe, compliant or certified.

Allowed:
- "quantum" and "post-quantum" as names of algorithms and marks (`pqc: vulnerable`, "a sufficiently large quantum computer could break").

A pattern list cannot judge a sentence, so `claim-checker` reviews the pages after the script passes.
