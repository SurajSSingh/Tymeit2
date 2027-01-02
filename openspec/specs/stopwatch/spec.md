# stopwatch Specification

## Purpose

Capture the details of a timed activity while they are still fresh and keep them with its duration.

## Requirements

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
