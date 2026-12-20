# Research: endpoint findings and reports

## Every row that applies
- Decision: `classify` returns a list: RSA key transport, then the group row, then legacy protocol, plus the large ClientHello failure.
- Rationale: today `row_id` returns one id, so one condition hides another. The CBOM, JSON and HTML writers already take a list.
- Alternatives: a second list only for reports. Rejected: formats would disagree.

## Order of findings
- Decision: key exchange and certificate findings form one list, by severity and then taxonomy order, for `json`, `text` and `html`.
- Rationale: the CBOM sorts by place and rule id in `torvon-cbom`, shared with `scan repo`; changing it would change repository output.
- Consequence: FR-005 and FR-006 were corrected to say so.

## When a target is `partial`
- Decision: status `ok` and at least one of: a probed group with no answer (reset or timeout) or not measured; a protocol version or RSA key transport not measured. Groups this tool never probes do not count.
- Rationale: the same answers the classification already treats as unknown.
- Display, in `text` and `html` only: "no answer (reset)" and "not measured (reason)", never "no" or "OK". `json` and `cbom` keep their codes.

## Issuer name
- Decision: `CertificateInfo` gains `issuer_name`, the organization and common name read from the certificate.
- Alternatives: splitting the distinguished name string. Rejected: values may hold commas.

## Run facts and the date
- Decision: the command passes version, instant, exit code and `--fail-on` to the report. The instant comes from `run_stamp`, the same as the CBOM, so `SOURCE_DATE_EPOCH` makes the page reproducible.
- The exit status is computed before rendering.

## Color
- Decision: the existing rule (`color_enabled`: standard output and error are terminals, no opt-out), and never with `--out`.
- Alternatives: looking only at standard output. Rejected: two rules in one tool.

## HTML links and the mark
- Decision: reference links are `href` values from `taxonomy.toml`. The page still loads nothing. The test that forbids `https://` anywhere changes to forbid loading (`src=`, `<link`, `@import`, `url(`) and any address that is not in the taxonomy.
- Decision: the mark is an inline SVG copied into the report crate. Including it from `docs/` would tie a crate to the documentation folder.
- Section anchors are `target-1`, `target-2`, by position.
