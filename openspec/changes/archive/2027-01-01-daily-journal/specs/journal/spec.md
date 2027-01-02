## ADDED Requirements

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
