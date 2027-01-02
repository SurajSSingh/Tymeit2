# Design

## Approach

The Rust journal stores ordered tracker tags with optional question wording on a timer. Missing lists in old journals mean no prompts. An explicit setup action reuses the starter definitions for compatible timers without questions. The existing timer action saves the interval. Svelte then opens one optional form. A second journal action validates explicit answers against the linked trackers and appends them to the same entry. Both platforms use the existing journal command.

## Tried

- Stopped Sleep after 27,000 seconds in the WebAssembly journal, reopened it and added an energy reading to that entry. The single interval retained both endpoints and Energy averaged 4. A separate answers table is unnecessary.
- Ran both [prototype fixtures](https://github.com/AJayClauGermany/nomie-2-time-it-prototyping/tree/main/tests/fixtures) through the importer. The 6.1 file yielded nine trackers and zero entries. Its dates use ISO strings and its survey is a note template with a single timer. Parse offset timestamps and recover unambiguous question lists.
- Opened an old journal with the existing starter definitions. Getting all three routines required adding five answer trackers and a timer. Offer the same starter set on request, leaving configured timers alone.

## Decisions

- A stop is durable even if the form is dismissed. Unanswered controls stay blank because the [prototype findings](https://github.com/AJayClauGermany/nomie-2-time-it-prototyping/blob/main/docs/FINDINGS.md#coming-from-nomie) show how default ones distort totals.
- A Nomie note template with one timer can supply that timer's questions. Leave ambiguous associations to the user. Keep existing local settings on merge and show imported associations in preview.
- Keep free text readable alongside its tag. Use existing value syntax for measurements. The journal remains editable and searchable.

## Risks

Deleting a question tracker or turning it into a timer could leave a broken link. Prune those links without touching past text. Test reload, merge conflicts, skip and invalid answers. Older survey notes can contain unintended ones. Preserve their original text because intent is uncertain.

## Open questions

None
