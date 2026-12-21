## ADDED Requirements

### Requirement: The app carries the sporvaerk logo

The packaged frontend MUST show the sporvaerk wrench logo as its header brand and browser icon: `icon-96.png` beside the header wordmark, `favicon.ico` plus a 32x32 PNG for the tab, and `apple-touch-icon.png` for touch devices. The upstream `favicon.svg` MUST be gone.

#### Scenario: The page links the sporvaerk logo

- **WHEN** the launcher serves `/setup`
- **THEN** the HTML has an `<img src="/icon-96.png">` header brand, a `favicon.ico` icon link, an `apple-touch-icon` link, and no `favicon.svg`

#### Scenario: The logo assets are served

- **WHEN** `/favicon.ico`, `/icon-96.png` and `/apple-touch-icon.png` are requested
- **THEN** each answers 200 with the ICO/PNG magic bytes, and `/favicon.svg` answers 404

#### Scenario: The old vector icon is retired

- **WHEN** the built frontend's static directory is inspected
- **THEN** `public/favicon.ico`, `public/favicon-32.png` and `public/apple-touch-icon.png` exist and `public/favicon.svg` does not
