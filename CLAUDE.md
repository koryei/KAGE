# KAGE: project rules for AI assistants and contributors

KAGE (Koryei's Advanced Game Engine) is a Rust, WebAssembly and WebGL 2 open-world engine. The goal of the first phase is a driving, flying and walking proof, tested in Chrome, with GTA 5-style lighting and GTA 4-style vehicle weight. The plan is in [`PLAN.md`](PLAN.md).

**KAGE is parked (2026-12-29): the maintainer stopped the project. Do not start work or spend on it unless they ask.**

## Rules
- Cargo workspace; members live in `packages/` (core, render, physics, world, assets, web). Say "package", not "crate".
- Keep functions short and clear. Write comments in plain language that explain why, not only what.
- No function keys in the game (MacBook keyboards). No Cmd or Ctrl shortcuts either.
- The code is Apache-2.0 (see `LICENSE`).
- Assets must be CC0 or clearly licensed. Never add ripped game assets or real-world car badges and names.
- Never commit secrets. Keys live in a git-ignored `.env`; `.env.example` holds placeholders only.
- One module per change, about 300 lines at most per file, and every change has a command that proves it (`cargo check`, `cargo test`, a shader validation test).
- Never commit to `main`; use a branch and a pull request. Commit messages follow Conventional Commits.
- Phase 1 ends at Gate G1 (the scorecard in `PLAN.md`). Do not start Phase 2 work before it passes.

## Where things stand (2026-12-12)
Everything is on `main`, the only long-lived branch: work happens on a short branch that is merged and deleted. Driving, crashes, breakable street furniture, the helicopter, traffic and pedestrians work. Walking, jet flight and sound are not built, and the look has not passed Gate G1. Next: a person drives it and says how the handling feels.
