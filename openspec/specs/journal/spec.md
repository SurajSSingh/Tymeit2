# journal Specification

## Purpose

Keep a personal journal across a move from Nomie and record time alongside everyday measurements.

## Requirements

### Requirement: Local migration

Tymeit SHALL preview a Nomie 6 JSON backup before merging, report skips, and keep local entries on repeated imports. It SHALL support exporting and reading a Tymeit backup.

#### Scenario: Repeat after a correction

- **WHEN** I import a book with entry a, edit a and import that book again
- **THEN** I see one copy of a with my correction

#### Scenario: Cancel a preview

- **WHEN** I select a file with two new notes and cancel
- **THEN** neither note appears in my journal

### Requirement: Log and review

Tymeit SHALL support custom trackers, timestamped text with tags and values, searchable history, corrections, deletion and daily statistics.

#### Scenario: Two glasses

- **WHEN** I save "Lunch #water(2) @sam +work" and search for "@sam"
- **THEN** I see the note and my water total for the day includes two glasses

### Requirement: Persistent timers

A timer SHALL continue across reloads and record elapsed time when stopped.

#### Scenario: A break

- **WHEN** I start a timer at noon, reopen the app and stop it at 12:10
- **THEN** I have a ten minute entry

### Requirement: Offline use

The installed app SHALL open and record local entries offline after the first successful installation.

#### Scenario: No signal

- **WHEN** I open the installed app offline and log a coffee
- **THEN** the coffee is still there after reload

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

### Requirement: Routine saves in large web journals

The web app SHALL keep older history out of routine timer and logging writes once the journal has been partitioned. Export SHALL include all entries and their source metadata.

#### Scenario: Timing after a large import

- **WHEN** I import 53,000 hourly entries, reload, start and stop a timer and export my journal
- **THEN** the timer writes affect only recent data and the export contains 53,001 entries

### Requirement: Standalone surveys

A Nomie note template with at least two distinct known non-timer fields SHALL offer them in template order. Repeating an import SHALL offer missing fields on an empty note tracker and preserve existing configured questions.

#### Scenario: Answer part of a survey

- **WHEN** I open a survey containing #mood and #energy, set only the mood slider to 4 and save
- **THEN** one survey entry contains #mood(4) and no energy reading

### Requirement: Web update notice

The web app SHALL announce a waiting update and let me keep working or reload. It SHALL prevent an update reload while a quick note is unfinished or a save is pending.

#### Scenario: Postpone an update

- **WHEN** a new build finishes installing while I type a note and I choose Later
- **THEN** the note remains in place and I can apply the update from More once I finish

### Requirement: Background import preview

The web app SHALL show progress while preparing a backup and allow continuing work. A cancelled or outdated preview SHALL leave the journal intact. Only confirmation can publish the complete import.

#### Scenario: Save while preparing a backup

- **WHEN** I hide a 53,000-entry preview and log a coffee
- **THEN** the preview cannot replace my coffee with an earlier copy of the journal

### Requirement: Recent corrections

Editing or deleting a recent note without moving it into older history SHALL use the same bounded web writes as logging.

#### Scenario: Remove an accidental log

- **WHEN** I delete today's most recent entry after importing six years of notes
- **THEN** that entry disappears without rewriting the older years

### Requirement: Scale defaults

Valid Nomie scale defaults SHALL be available in logging and questions. A repeat import SHALL preserve configured local defaults. Unanswered questions SHALL remain optional.

#### Scenario: Zero is a valid default

- **WHEN** I import a scale from -5 to 5 with a default of 0
- **THEN** its slider opens at 0 and I can change the default in tracker settings
