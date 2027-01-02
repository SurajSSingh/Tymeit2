# Retrospective

## Cause

Keeping one portable document made exports simple. It also made every timer tap validate, sort, interpret and rewrite the entire journal. The board scanned all entries to show four notes. Import used templates to set timer questions and discarded the fields on the note itself. A waiting service worker had no visible control.

## Why nothing caught it

Small examples hid the cost of old entries. Tests opened surveys through timer stops only. The offline test installed a single build.

## What we changed

IndexedDB saves the active week and later entries with trackers. It writes older history separately in the same transaction when necessary. The history identifier participates in the comparison against stale writes. The first save upgrades old journals. Full reads still validate both parts. The compact timeline stops at four matches.

The 53,000-entry test checks the size of the frequently written record and the contents of the complete export. On the same Mac the Playwright start and stop times went from 383 and 475 ms to 63 and 285 ms. These include browser automation. Tests cover stale tabs, deleting older notes, recovered survey fields, explicit answers and postponing updates with an unfinished draft.

All 36 unit tests and nine project checks passed. The headless shell could not verify system notifications or installability. The separate environment check could not copy the schema in this workspace.

## Specs and decisions

Corrected. The journal spec now covers large histories, standalone surveys and waiting updates. No architecture decision changed.
