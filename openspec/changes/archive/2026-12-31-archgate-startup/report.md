# Report

## What is wrong

On macOS inside Fence, the documentation check exits with status 1 after OpenSpec succeeds. Archgate prints nothing, even with `--version`. Finishing a change stops before the archive step.

## Expected

GEN-004 keeps local secrets private. Agents should be able to check the rules required by GEN-001 and GEN-002 and finish a change under those limits.

## Reproduce

Run `mask check docs` from the repository root inside Fence with Archgate 0.63.0 installed. OpenSpec reports that all three specs and both archived changes passed. The command exits with status 1 before any Archgate results appear.
