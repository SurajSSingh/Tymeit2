# Retrospective

## Cause

The default advisory database lives under `~/.cargo`. The audit could read the database in Fence but could not take the exclusive lock it needed.

## Why nothing caught it

Setup ran the audit before starting Fence. It only tried the documentation checks inside Fence on Linux.

## What we changed

We adopted the cache location from [template PR #14](https://github.com/AJayClauGermany/rust-tauri-svelte-template/pull/14). The launcher creates `~/.cache` before starting Fence so Linux can grant access. The audit now keeps the database and lock in `~/.cache/cargo-deny`.

Setup runs the audit and the documentation checks inside Fence on Linux and macOS. Changes to `deny.toml` trigger it. Both Archgate commands now get empty standard input.

The audit passed with a fresh cache on macOS. All nine web and desktop checks passed. A separate step after them could not copy `.env.schema` to a temporary directory in Fence.

## Specs and decisions

Unchanged. GEN-004 still protects the same files.
