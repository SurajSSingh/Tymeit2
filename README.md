# Tymeit

A local journal for notes, habits and time. This is a fresh start for [Tymeit](https://github.com/SurajSSingh/Tymeit). The tracker board and note syntax follow [Nomie 6](https://github.com/open-nomie/nomie6-oss). The [Time It prototype](https://github.com/AJayClauGermany/nomie-2-time-it-prototyping) informed the preview and timer model. The interface uses [Skeleton](https://www.skeleton.dev/) with Tailwind.

## Start tracking

Tap a counter once, choose a rating, or tap a timer to start and again to stop. A timer keeps its start time across restarts. A stopped timer records seconds at its end time. Open the entry to see the interval and notes logged during it. Use the date controls for missed days.

Write `Lunch #water(2) @sam +work` to log two glasses. Search for any part in Timeline, then open a result to edit its text or time or delete it. Stats shows seven local days ending on the selected date. Add a tracker for any tag you want to see there.

## Questions after a timer

In a new journal, try **Sleep**, **Exercise** or **Eating**. Tap once to start and again to stop. The time is already saved when the questions appear. Choose a rating, tap it again to clear it, or leave any field blank. **Skip** keeps the time alone. **Save answers** adds the answers to the same entry, such as `#sleep(27000) #rested(4)`. They count on the day you stopped.

In an existing journal, choose **More → Add starter questions** to add the examples. This skips running timers, timers with questions and tags of incompatible types. Existing entries stay intact.

For a custom routine, use **+** to create any missing trackers first. For example, make Groggy and Rested scales from 1 to 5, or Food a note. Open the timer’s **⋮** menu, choose **After stopping → Add follow-up tracker**, and enter a question or leave the tracker name as the prompt. Repeat in the order you want and save the timer. Removing a question leaves past entries intact.

## Moving from Nomie

1. Keep your original Nomie export in a private place. In Nomie 6 choose **More → My Data → Backup Now**. Stop active timers first if the activity is finished.
2. If you already use Tymeit, save **More → Export Tymeit JSON** before merging. Use a fresh browser profile for a rehearsal. In a fresh journal, import before logging anything so the unused starter trackers give way to your Nomie setup.
3. Choose **Import Nomie** and select the JSON file. Check the date range, duplicate notes, skipped items and tracker conflicts. **Shareable counts only** gives you a diagnostic summary without names, dates, notes, IDs or coordinates. Review the counts before sharing them. Cancel makes no changes.
4. For each new timer with a start time, check its date. Tick **Resume** only if the activity is still in progress. An unchecked timer starts idle and adds no elapsed time. Nomie starts default to unchecked. A Tymeit restore defaults to resuming.
5. Confirm, then check a few old dates, measurements and timer intervals. Export Tymeit JSON and restore that file in another fresh profile. Compare counts and spot-check the same entries before making Tymeit your daily journal.

The importer reads Nomie 6 books, earlier JSON event arrays with numeric or offset ISO timestamps, and Tymeit JSON. It keeps note text, end times (or starts), tracker names, units, scales, choices and the first matching board per tag. Log-only files get numeric trackers. Repeated imports keep local edits, tracker settings and running timers. When Nomie reuses an ID for different text or times, Tymeit retains distinct versions and flags them for review. Deleting a note and importing the original again can bring it back.

Totals understand simple arithmetic such as `#pages(10+5)` and compatible units such as `#walk(1.6mile)` on a kilometre tracker. Values with an unknown tracker or unsupported unit remain in the text. A one-second timer value in a tagged Nomie survey that asks about that timer is treated as a likely default. The text stays intact. Edit the value to `1.0` if it was a genuine one-second stop.

If a Nomie note template contains exactly one known timer, the import preview lists its other known trackers as questions for that new timer. Multiple timers in a template need manual setup. Existing timers keep their settings unless you choose more questions.

**Suggested questions** looks for the same tracker at two or more distinct stops of a timer in the backup. It counts tags in the stop entry and in notes up to three minutes later if only one stop could match. For example, logging Mood after two of three Sleep sessions offers Mood with “2 of 3 stops”. Duplicate entries and repeated tags count once. Running timers are skipped.

Select individual questions or **Select all** before confirming. Leaving them unchecked keeps your current setup. You can import the same backup again to add questions without duplicating notes. Only stopping a timer triggers questions today.

**Keep both backups private.** Tymeit exports contain plain text, including imported coordinates, place names, time offsets, scores and pin information when present. Location-only records with coordinates use the place name or “Location”. Unsupported tracker types become note prompts. Attachments, contacts, dashboards, plugins, goals and unreadable records stay in the original Nomie file.

There is no sync. Each browser profile and origin has its own store. Desktop storage is separate. Export reads the latest saved journal for that store. If a save reports another window has changed the journal, copy your unsaved text before reloading and trying again.

## Install and publish

In the repository settings select **Pages → Build and deployment → Source → GitHub Actions**. The Web workflow tests the production app under `/Tymeit2/` and deploys that build after a successful run on `main`. Pull requests only run the tests.

Visit [Tymeit](https://surajssingh.github.io/Tymeit2/) online once after deployment. Use your browser’s install command or **Share → Add to Home Screen** on iOS. Open the installed app online before taking it offline. Check that your entries are there before removing another copy.

For a local production preview, run `pnpm --filter web build --base /Tymeit2/` and `pnpm --filter web exec vp preview --base /Tymeit2/`. Plain `mask build web` builds at the origin root for desktop and local use.

## Where things are

| Folder           | Contains                                               |
| ---------------- | ------------------------------------------------------ |
| `crates/core`    | Application logic, no Tauri                            |
| `crates/cli`     | Command-line interface to the core                     |
| `crates/storage` | Key-value storage, as a JSON file or SQLite            |
| `crates/desktop` | Tauri shell around the core                            |
| `crates/env`     | Environment variables, generated from `.env.schema`    |
| `crates/wasm`    | The core as WebAssembly, for browsers                  |
| `web`            | The interface, in Svelte                               |
| `openspec`       | What the app does, and the changes in progress         |
| `docs`           | How things are done, and why they are built this way   |
| `skill-library`  | Skills for agents, to pick from. Inactive until copied |

## Setup

[mise](https://mise.jdx.dev) installs everything, in the versions this project uses. [Install it and activate it in your shell](https://mise.jdx.dev/getting-started.html), then run this in the repository:

```bash
mise trust && mise bootstrap
```

On Debian and Ubuntu, that includes system libraries, and asks before installing them. Elsewhere, install [what Tauri needs](https://v2.tauri.app/start/prerequisites/) yourself first. If you only work on the interface, leave them out with `mise bootstrap --skip packages`.

If your own mise configuration has a `[bootstrap]` section, this applies it too.

Where a host is blocked, as in many cloud sessions, `scripts/setup-without-mise.sh` installs the same tools from crates.io, npm and apt. It needs Node.js, pnpm and rustup.

If you use Nix, `nix-shell` has the tools instead of mise. [docs/nix.md](docs/nix.md) explains it.

From then on, [Mask](https://github.com/jacobdeichert/mask) runs everything, so there is no need to remember what uses pnpm and what uses Cargo.

```bash
mask dev desktop
```

`mask dev` runs the app in a browser, at http://localhost:5173.

`mask --help` lists all commands, and [maskfile.md](maskfile.md) shows what each one runs. [AGENTS.md](AGENTS.md) explains how to add a feature.

## Trying it without setting anything up

CI builds the app for every pull request. On the page of the repository, open Actions, then Builds, then the latest run. The files are at the bottom, below "Artifacts". Downloading them needs an account at GitHub.

- **macOS:** open the `.dmg` and drag the app to your applications. macOS blocks it at first, because it is not signed with a certificate. Allow it in System Settings, below Privacy & Security, with "Open Anyway".
- **Debian and Ubuntu:** install the `.deb` with `sudo apt install ./<file>`.
- **Other Linux:** make the `.AppImage` executable with `chmod +x <file>`, then start it.

Releases are prepared but switched off: see [the draft workflow](.github/drafts/release.yml).

## Working with agents

```bash
mask agent claude
```

This runs an agent in a sandbox, on macOS and Linux. It can edit the project, run its tests, install packages and read documentation. It cannot reach other websites, read your SSH keys, use the logins that Git, `gh` and npm saved, or see secrets that [.env.schema](.env.schema) describes. So it has nothing to push or publish with. Any agent works: `mask agent codex`, `mask agent opencode`, `mask agent pi`. Install the agent yourself first.

- [fence.jsonc](fence.jsonc) holds the limits. Add websites there.
- `mask sandbox` checks that it works on your computer. On Ubuntu 24.04 and later, AppArmor may first need [permission for it](https://github.com/fencesandbox/fence/blob/main/docs/troubleshooting.md).
- `mask env` says which environment variables are missing or wrong. Put your values in `.env.local`.

What it does not cover: an agent can read most other files in your home folder, and environment variables that `.env.schema` does not mention. A token there, or in the address of a Git remote, still works. The code it writes also runs without limits once you run it yourself, so look at the changes first.

---

Made from [a template](https://github.com/AJayClauGermany/rust-tauri-svelte-template), as it was on 2026-12-29. [Its changelog](https://github.com/AJayClauGermany/rust-tauri-svelte-template/blob/main/CHANGELOG.md) says what has been fixed since.
