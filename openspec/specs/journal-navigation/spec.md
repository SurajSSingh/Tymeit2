# journal-navigation Specification

## Purpose

Help someone find a tracker and record notes while browsing a large journal.

## Requirements

### Requirement: Reach the journal controls

Track SHALL keep quick notes and main navigation available when the tracker list scrolls. Navigation SHALL appear below the note on phones and beside the journal on wide screens.

#### Scenario: End of a long board

- **WHEN** I scroll to the last of 30 trackers on my phone
- **THEN** I can use that tracker and type a quick note without scrolling back to the top

### Requirement: Find activity

The board SHALL offer visible tracker search and distinguish active timers and logged trackers from unused trackers with colour and text.

#### Scenario: Find water

- **WHEN** I record two glasses and search for water on the Health board
- **THEN** Water shows 2 glasses in a highlighted tile and Coffee is filtered out

### Requirement: Arrange board tabs

Track SHALL offer controls to reorder board tabs on this device and keep All first.

#### Scenario: Move Health

- **WHEN** I move Health ahead of Work and reload
- **THEN** Health remains ahead of Work and the same trackers are on both boards
