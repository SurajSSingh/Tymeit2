# Report

## What is wrong

Two tabs can both confirm a save and lose one note. An idle tab can download a backup without newer notes. Distinct Nomie notes with a shared ID disappear. Old timers resume without warning. Some measurements disappear from totals. The macOS bundle check fails before the launch delay.

## Expected

Local migration in the journal spec requires a readable backup, a preview and preservation of local entries. Persistent timers should retain intentional starts. Not specified for simultaneous writes. A successful save should survive a competing save. The macOS job should verify a launchable universal app.

## Reproduce

Run `pnpm --filter web exec playwright test migration.spec.ts --project=app --workers=1 --grep backup` with the two-tab regression test. Before the fix it printed `Current vs idle tab export: 1 0` and expected one saved entry but received an empty list. The concurrent save probe also recorded two success messages and one missing note.
