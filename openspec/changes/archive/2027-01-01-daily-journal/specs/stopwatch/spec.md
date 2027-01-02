## ADDED Requirements

### Requirement: Discard a session

A running timer and its stop questions SHALL offer an explicit discard with confirmation. Closing running controls SHALL keep the timer running. Confirming discard SHALL leave no log for that session.

#### Scenario: Abandon an accidental start

- **WHEN** I start Focus and confirm discard
- **THEN** Focus is idle after reload and no duration has been added

### Requirement: Review answers in the composer

Timer answers SHALL offer immediate save or editing in the quick note. Saving a draft SHALL update the same stop at its recorded time and preserve any earlier quick note draft.

#### Scenario: Add context to sleep

- **WHEN** I stop Sleep at 07:30, choose Rested 4, edit the quick note and add a comment at 07:35
- **THEN** the one entry ending at 07:30 contains the duration, rating and comment
