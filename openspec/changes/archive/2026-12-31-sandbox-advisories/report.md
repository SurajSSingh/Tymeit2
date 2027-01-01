# Report

## What is wrong

Inside Fence on macOS, the dependency audit stops before checking advisories. This also stops the desktop checks in `mask check`.

## Expected

Agents should be able to run the checks in AGENTS.md with the restrictions in GEN-004.

## Reproduce

Run `cargo deny check` in the sandbox. It reports `failed to acquire advisory database lock` for `~/.cargo/advisory-dbs/db.lock` on a read-only path.
