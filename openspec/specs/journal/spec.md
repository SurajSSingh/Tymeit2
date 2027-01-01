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
