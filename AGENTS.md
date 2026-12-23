# AGENTS.md — SigmaOS-libappindicator

SigmaOS component: **SigmaOS-libappindicator** — system-tray
appindicator library.

## Build & Test

```sh
cargo build
cargo test
make check   # if defined by Makefile
```

## Rules

- `#![forbid(unsafe_code)]` where applicable.
- GPL-3.0-or-later. SigmaOS identity only.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Keep `COMPONENT.toml`, `README.md`, `tools-sigmaos.sh` up to date.

## Repository Skill

- Read `.agents/skills/sigmaos-libappindicator-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
