## ADDED Requirements

### Requirement: Save and export the current journal

Tymeit SHALL reject a write based on a stale journal and SHALL export the latest validated state in the same store.

#### Scenario: Concurrent saves

- **WHEN** two tabs submit different notes from the same journal revision
- **THEN** every confirmed note survives a reload and a conflicting save displays a warning

#### Scenario: Export from an idle tab

- **WHEN** I save a note and request an export from a second tab that was already open
- **THEN** the exported journal contains that note

### Requirement: Review legacy records

The preview SHALL distinguish repeated notes, reused Nomie IDs, local edits, skipped records and unsupported measurements. It SHALL offer a counts-only summary, keep original note text and retain location records with valid coordinates.

#### Scenario: Two notes share an ID

- **WHEN** a Nomie backup contains A, B and A with the same ID and timestamp
- **THEN** I get both distinct notes, one duplicate and no new notes when I repeat the import

#### Scenario: Old measurements

- **WHEN** my notes include `#pages(10+5)`, `#walk(1.6mile)` on a kilometre tracker, and a value with an unknown unit
- **THEN** I see 15 pages and about 2.57 kilometres and the preview reports the uncounted value

#### Scenario: Private diagnostic summary

- **WHEN** I open the counts summary during preview
- **THEN** the summary contains only fixed labels and counts, without journal text, tags, dates, identifiers or coordinates

### Requirement: Review incoming timer starts

The preview SHALL let me resume each new running timer. Nomie starts SHALL default to stopped and Tymeit starts SHALL default to resumed. Existing timers SHALL keep their local state.

#### Scenario: Old running timer

- **WHEN** I import a Nomie backup made during Sleep and leave Resume unchecked
- **THEN** Sleep is idle and the gap since the backup creates no entry
