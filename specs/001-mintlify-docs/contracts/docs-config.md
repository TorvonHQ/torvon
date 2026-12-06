# Contract: docs/docs.json

Required by Mintlify:

| Field | Value |
|---|---|
| `$schema` | `https://mintlify.com/docs.json` |
| `name` | `torvon/scan` (shown after the page title in the browser tab) |
| `theme` | `mint` |
| `colors` | `primary` `#2465E6`, `light` `#8FB2FF`, `dark` `#1F57CC` |
| `background` | `decoration` `grid`; `color` light `#FFFFFF`, dark `#0A0E14` |
| `fonts.family` | `Geist` (rendering not confirmed) |
| `logo`, `favicon` | symbol only, `docs/logo/light.svg` and `dark.svg`; favicons `favicon-light.svg` and `favicon-dark.svg` |
| `navigation` | groups listed in `data-model.md` |

Optional, included: `navbar` links to the GitHub repository and to `https://torvon.io`, `footer` socials left out until real. No analytics or tracking integration is enabled (the site is the project's, but the tool promise is no telemetry; keep the site free of third-party trackers too).

Page frontmatter: `title`, `description` on every page.

Validation: `npx mint validate` and `npx mint broken-links` report no errors.
