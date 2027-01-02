# Proposal

## Why

A large backup leaves the app silent for over a minute. Everyday logging also loses scale defaults, makes recent deletions slow and gives no clear way to abandon a timer.

## What Changes

- Show import progress and prepare the preview in the background. Keep the active journal usable while the preview builds.
- Move board tabs, restore scale defaults and keep recent edits and deletions small.
- Distinguish closing, stopping and discarding a timer. Allow reviewing answers in the quick note before saving.

## Left out

Tag suggestions, changes to the main navigation and automatic sync. Import still needs review and confirmation.

## Question

Can a large preview run off the main thread without losing newer saves or changing which duplicate wins?

## Capabilities

Changed `journal` for imports, scales and recent corrections, `journal-navigation` for board order and `stopwatch` for cancellation and review.
