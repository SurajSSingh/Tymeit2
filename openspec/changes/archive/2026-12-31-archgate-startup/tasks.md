# Tasks

## 1. Reproduce

- [x] 1.1 Compare Archgate startup at the repository root and in `docs/` with the same binary inside Fence.

## 2. Fix

- [x] 2.1 Start Archgate without loading the root environment files for both strict checks and decision creation. Verify that the strict check still runs the repository rules.

## 3. Verify

- [x] 3.1 Run `mask check docs` inside Fence. Confirm that it reports a broken link and succeeds once the link is corrected. Run the project checks and tests.
