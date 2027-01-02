# Design

## Approach

Rust reports counts while converting and merging records. A web worker prepares the preview. The journal can hide it and continue logging. A preview belongs to the revision and date it was prepared against. Changes require a fresh preview. Confirmation replaces storage atomically. Recent edits and deletions reuse the small working copy.

Rust validates optional scale defaults and timer cancellation. Stop keeps the existing durable interval. An answer preview can become a quick note that edits the stop using its ID and timestamp. Svelte shows an explicit confirmation for discard. Board order is a device preference in the platform key-value store.

## Tried

A disposable worker ran the current WebAssembly import on 53,000 synthetic rows including a reused ID. The main thread ran 34 heartbeats at 15 ms intervals. The first row kept the original ID and the second became a variant. Sorting raw rows by date first could reverse those identities. Preserve file order through identification, then prioritize recent records for review.

## Decisions

Keep one confirmation for the entire file. Publishing a partial journal would defeat cancel, stale checks and cross-book duplicate detection. Keep quick save alongside draft editing. Keep navigation fixed and move only board tabs.

## Risks

Large copies still cost memory. Check progress, cancellation, stale previews, large exports and offline worker loading. Keep drafts distinct from new notes so edits cannot create duplicate durations.

## Open questions

None.
