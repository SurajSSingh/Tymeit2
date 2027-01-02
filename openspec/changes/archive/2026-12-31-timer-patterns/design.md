# Design

## Approach

Rust examines the retained entries whose IDs occur in the import. For each unambiguous stop, collect distinct answer trackers in that note and in the next three minutes. A separate note must have only one possible stop. Svelte shows optional questions and their counts. Apply the chosen links to the preview and commit once.

Keep the existing backup layout. Route question lookup through a typed timer event. Only the stop event has questions today. Later events can supply their own lists and answer destinations without changing the question controls.

## Tried

A WebAssembly import of two copies of a note containing Energy twice produced one saved entry. Adding a different ID gave two entries. Reimporting added zero. Count distinct retained sessions from the file, including matches on reimport, and count each tag at most once per session.

The prototype groups taps up to three minutes apart. A fixed window after stop avoids extending that window with each new tap. Require two sessions so one repeat is enough.

## Decisions

- Keep explicit survey defaults for new timers. Show inferred additions unchecked, with a bulk choice, since logging near a timer can be incidental.
- Use the merged tracker definitions and retained local text. Exclude existing links, running timers, template markers and automatic Nomie includes.
- Count only the imported history. Cancel discards selections and imported data together.

## Risks

People sometimes log unrelated activities back to back. Show the frequency and allow individual selection. Test duplicates, ambiguous timers, time boundaries, repeat import, and cancellation.

## Open questions

None
