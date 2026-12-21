# Brand the web UI sporvaerk

## Why

The packaged program is called sporvaerk everywhere else (the flake, the launcher app, the
docs) but its own web interface still says Tracefinity: the browser tab title, the header
brand, the setup heading, the login subtitle and the unreachable-server notice. The name
the user sees should be the name of the program.

## What Changes

- `frontend/src/app/layout.tsx`: `<title>sporvaerk</title>` and the header brand `sporvaerk`.
- `frontend/src/components/AuthGate.tsx`: the unreachable-server notice says `sporvaerk`
  (`AuthGate.test.tsx` expectations updated).
- `frontend/src/app/login/login-form.tsx`: `Sign in to your sporvaerk account.`
- `frontend/src/app/setup/page.tsx`: `Welcome to sporvaerk`.
- A new patch `patches/tracefinity-brand-sporvaerk.patch` applied on top of the bin-layout
  patch; `nix/tracefinity.nix` adds it, greps `Welcome to sporvaerk` and fails if `Tracefinity`
  is still in the built frontend, and runs `AuthGate.test.tsx` in the frontend unit check.
- `tests/e2e-tracefinity.py`: the served `/setup` HTML is titled and branded sporvaerk with no
  `Tracefinity` left; the `/login` copy names sporvaerk.
- docs `docs/usage-tracefinity.md`, DECISIONS, MILESTONES M16, spec delta.

Not changed on purpose: internal identifiers keep their old names so existing state keeps
working — `tracefinity-*` localStorage keys, the `application/x-tracefinity-bin` drag MIME
type, the `tracefinity-*.jpg` download file names, the upstream docs URL, the launcher
binary and the backend API title (its docs pages are disabled).
