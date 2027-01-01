# Retrospective

## Cause

The documentation script launched every command from the repository root. Archgate 0.63.0 embeds Bun, which tries to load `.env.local` before running any command. Fence denies access to that file. On macOS the process exited with status 1 and no output. A minimal Bun program failed the same way and ran with `--no-env-file`.

## Why nothing caught it

Setup checked the rules before entering Fence. The sandbox test checked that secrets stayed private but never started Archgate. During verification we also saw Archgate treat inherited input as a list of files and report success with zero rules.

## What we changed

Start Archgate from `docs/` for checks and decision creation. It finds the repository by walking up from there. Give the full check empty standard input. A broken link outside `docs/` failed even with unrelated text on standard input. Correcting the link restored all 19 passing rules. Setup now runs the documentation check inside Fence as well.

## Specs and decisions

Unchanged. GEN-004 still protects local secrets. The same rules enforce the same decisions.
