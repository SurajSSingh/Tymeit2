## ADDED Requirements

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
