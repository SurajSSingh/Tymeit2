# Tasks

## 1. Bring a journal across

- [x] 1.1 Initialize Tymeit and add Rust journal actions. Test repeated imports after correction, daily values, backup round trips and elapsed time after reload in Rust.

## 2. Use it on a device

- [x] 2.1 Connect both platforms and build the tracker board, timeline, stats and backup controls. Cover preview cancellation and searching for @sam with a browser test. Document supported data.
- [x] 2.2 Set up Pages and cover saving offline across reloads with a production browser test. Document publishing and installation.

## Verification

Rust workspace tests, Clippy, the frontend checks and a production build under `/Tymeit2/` passed. With a simulated DOM, IndexedDB and cache, the built code handled import cancellation and confirmation, search, timer intervals, editing and reopening offline. The Chromium tests are included for CI. Local Chromium could not bind its profile socket in Fence, so installation and visual checks still need a real browser.
