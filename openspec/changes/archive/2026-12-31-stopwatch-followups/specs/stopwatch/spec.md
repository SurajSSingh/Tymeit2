## Purpose

Capture the details of a timed activity while they are still fresh and keep them with its duration.

## ADDED Requirements

### Requirement: Choose questions per timer

People SHALL be able to link non-timer trackers to a timer, choose question wording and remove links. The choices SHALL survive reload and backup. Removing a linked tracker or changing it into a timer SHALL retire its question without rewriting notes.

#### Scenario: Capture energy

- **WHEN** I add Energy to Focus with the question "How much energy is left?" and reopen the app
- **THEN** stopping Focus asks that question using the Energy scale

### Requirement: Stop before asking

The journal SHALL save elapsed time at stop and immediately offer any linked questions together. Skipping or closing SHALL keep the duration. A timer with no questions SHALL stop without a form.

#### Scenario: Skip breakfast details

- **WHEN** I start Eating at 08:10, stop at 08:25 and close the questions
- **THEN** the journal has one 15 minute session and no food answer

### Requirement: Record only chosen answers

The journal SHALL keep only answered questions in the same editable entry as the duration. Answers SHALL contribute to the corresponding tracker totals at the stop time. New journals SHALL include Sleep, Exercise and Eating with relevant questions.

#### Scenario: Waking up

- **WHEN** I stop Sleep at 07:30, leave Groggy blank and save Rested as 4 at 07:35
- **THEN** the sleep entry ends at 07:30, Rested shows 4 and Groggy has no reading

### Requirement: Bring over Nomie timer questions

Import SHALL accept Nomie 6 timestamps with UTC offsets and offer the other known trackers in a single-timer note survey as questions on a new timer. Existing local settings SHALL take priority.

#### Scenario: Morning survey

- **WHEN** I import a new Sleep timer and a Nomie note template containing "#sleep #mood #energy"
- **THEN** I can see the proposed questions before import and stopping Sleep after import asks about Mood and Energy

### Requirement: Add starter questions to an existing journal

Existing journals SHALL keep their settings by default. On request the app SHALL add missing starter timers and their compatible question trackers, preserving existing questions, running timers and entries.

#### Scenario: Keep a custom sleep survey

- **WHEN** I add starter questions with Energy already linked to Sleep and no Eating timer
- **THEN** Sleep still asks only about Energy and Eating asks what I ate
