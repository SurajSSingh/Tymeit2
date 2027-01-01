# Design

## Approach

Rust owns a versioned journal, interprets tags and prepares a candidate journal for each action. Svelte supplies local calendar boundaries and renders the result through the platform service. Save each accepted journal in one write to IndexedDB or the desktop store. A completed timer records its duration in seconds in the note. Recover its start from its end and duration to show notes logged inside the interval. Keep pending imports separate until confirmation.

## Tried

Nomie's export code writes a path map. The prototype reads repeated books and interprets timer numbers as seconds. I ran a two-book fixture through a map keyed by log ID, once with a JSON string as a book. Only one entry remained. After editing the note and replaying both books the correction survived. Use the same local-first rule for tracker tags.

## Decisions

Preserve original text for corrections and portability. Store timer starts so a closed window does not interrupt them. IndexedDB gives large journals more room than localStorage. The original Nomie file remains the source for unsupported data.

## Risks

Older backups may contain unsupported fields. Report skipped records and explain omitted sections before merging. Keep the original backup. Browser storage may fill up. Show write failures and keep the saved state.

## Open questions

None
