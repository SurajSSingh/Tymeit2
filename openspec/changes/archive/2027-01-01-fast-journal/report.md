# Report

## What is wrong

On Android a timer can appear to start nine seconds late in a journal with 53,000 entries and 55 trackers. Opening an imported Nomie survey shows a blank note. The web app gives no indication when an update is waiting.

## Expected

Persistent timers and Log and review should work with imported history. Not specified for latency, standalone surveys or update notices. Common taps should respond promptly. Survey tiles should offer their linked inputs. People should choose when to reload.

## Reproduce

Run `pnpm --filter web exec playwright test large.spec.ts --project=app`. Chromium printed `start / stop ms 383 475` on a Mac. The survey assertion failed with `Expected: 3 Received: 0` sliders.
