---
id: ARCH-003
title: SvelteKit only where there is no Rust
domain: architecture
rules: false
files: ["web/**"]
---

## Context

The frontend used SvelteKit, as a single-page app without a server. In a Tauri app, that raises the question of where logic belongs, in SvelteKit's server code or in Rust, although that server code can never run there.

Decided in December 2026, after building [Audio Noter](https://github.com/AJayClauGermany/audio-noter/pull/1) with the template.

## Decision

Svelte shows the interface, and Rust does everything else. `web` is plain Svelte, built by Vite. In browsers it is the same, with the core as WebAssembly.

## Instead of

- **SvelteKit everywhere, with a rule against server code.** It needs an explanation for each part that must not be used, and the app used little of it: two pages and the list of files for the service worker.

## Consequences

- There is no router. Most desktop apps switch between views with state. Add a router once there are addresses worth having.
- The service worker gets its list of files from `web/scripts/service-worker.ts` instead of from SvelteKit.
- Reconsider if the app needs many pages, or a server of its own next to Rust.

## Enforced by

- `web/package.json` does not contain SvelteKit, so importing it fails.
