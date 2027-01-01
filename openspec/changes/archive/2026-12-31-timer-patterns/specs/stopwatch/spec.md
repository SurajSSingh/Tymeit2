## ADDED Requirements

### Requirement: Recognize repeated timer routines

Import SHALL suggest a known tracker recorded with the same timer in at least two distinct stops in the file. Each stop counts once per tracker. A separate entry up to three minutes after a stop counts only when the match is unambiguous. Timers, active sessions, existing questions and automatically included tags SHALL be excluded as suggestions.

#### Scenario: Morning routine

- **WHEN** two of three Sleep entries have Energy, once in the same note and once two minutes later
- **THEN** the preview offers Energy after Sleep and shows 2 of 3

#### Scenario: Duplicated book

- **WHEN** the same log with Sleep and two Energy tags appears twice
- **THEN** it counts as one stop and produces no suggestion

### Requirement: Choose suggested questions

The preview SHALL let people choose individual suggestions or all of them. Inferred questions SHALL start unchecked. Confirmation SHALL append chosen questions without changing existing prompts or notes, including when importing the same file again. Cancel SHALL discard all choices and data from the preview.

#### Scenario: Choose one question on reimport

- **WHEN** I reimport the same backup and choose Mood but leave Coffee unchecked for Sleep
- **THEN** stopping Sleep asks my existing questions and Mood, and my timeline has no duplicate entries

#### Scenario: Change my mind

- **WHEN** I select all suggestions and cancel
- **THEN** the original journal and timer settings remain unchanged
