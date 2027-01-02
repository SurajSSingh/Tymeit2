# The sandbox for agents

`mask agent claude` runs an agent with the limits in `fence.jsonc`. It works the same with `codex`, `opencode`, `pi` and any other command. [GEN-004](decisions/GEN-004-agents-in-a-sandbox.md) says why.

If `FENCE_SANDBOX` is set, you are in it:

- Only some websites are reachable. Where to start reading: `/llms.txt` at svelte.dev, tauri.app, viteplus.dev, shadcn-svelte.com, mise.jdx.dev and varlock.dev, and `https://docs.rs/<crate>`. If you need another, ask the user to add it to `fence.jsonc`.
- These cannot be changed: `fence.jsonc`, `.env*`, `maskfile.md`, `mise.toml`, `shell.nix`, `nix/`, `scripts/agent.sh`, `scripts/env.sh` and Git's configuration and hooks. Show the user the change you want instead.
- There are no logins for Git, `gh` and npm. Commit, and leave pushing, publishing and changes on GitHub to the user.
- Values of secrets are hidden. Read `.env.schema`, and ask the user to run `mask env`.

Do not work around a limit. Say what was blocked and why you need it.

## Archgate

Run `mask check docs` to check the rules. Archgate 0.63.0 uses Bun, which tries to load `.env.local` in its working directory. At the repository root on macOS, that can make even `archgate --version` exit silently inside Fence. The documentation commands start Archgate in `docs/`, where it finds the same project without reading the root environment files.

## Browsers on macOS

Full Chromium reads `kern.hv_vmm_present` at startup and crashes when Fence blocks that read. Inside Fence on macOS, `mask look` and `mask test web` use Chromium's headless shell instead. It does not need that setting.

If you set up the project before this change, run `mise bootstrap` outside the sandbox to install the shell. Start a new sandbox to pick up the permissions in `fence.jsonc`. To check screenshots from a regular terminal, run `mask agent "mask look /"` and look in `web/.screenshots/`.

Run `mask browser` and `mask e2e web` outside the sandbox. They need the full browser, including support for notifications and installing the app.
