# FreeTube Profile Manager

Shows which channels are in which [FreeTube](https://freetubeapp.io) profiles, and moves them around.

- **See everything at once:** one row for each channel, one column for each profile. Tick a box to add a channel, clear it to take it out. Search, or show only channels that are in no topic yet, in one profile, or not in it.
- **Move many at once:** select channels, then add them to a profile, remove them, or move them from one to another.
- **Keep profiles apart:** a channel can then only be in one of them. Putting it in one takes it out of the others.
- **Cover every channel:** "Make A–Z profiles" spreads all channels alphabetically over as many profiles as that takes, with at most 124 in each. Use it again after subscribing to more.

## FreeTube stays in charge

FreeTube's own file, `profiles.db`, is the only place that has your profiles. This app keeps only the changes that you have not saved yet, and your rules about what to keep apart.

- **Close FreeTube before you save.** While it is open, it would undo the changes, so the app refuses. You can still look around and plan.
- **FreeTube wins.** If you change a channel's profiles in FreeTube after planning a change for it here, FreeTube's version stays, and the app says so.
- **Before each save**, the file is copied to `profiles.before-profile-manager.db` next to it. To go back, close FreeTube and give the copy the name `profiles.db`.

The app cannot remove a subscription or delete a profile. Do that in FreeTube. It finds FreeTube installed as usual or as a Flatpak, but not the portable version.

## Why 124?

Up to version 0.24, FreeTube switches to RSS as soon as a profile has 125 channels. Since version 0.25, it loads large profiles in batches of 80 instead, with a pause in between, and does not switch any more.

## Try it without setting anything up

GitHub builds the app for Linux and macOS for every pull request, and for `main`. Open the latest successful run of [Builds](https://github.com/AJayClauGermany/freetube-profile-manager/actions/workflows/builds.yml), and download a file under "Artifacts", at the bottom. That needs a GitHub account, and the files are kept for 30 days.

- **macOS**, Apple Silicon and Intel: open the `.dmg` and drag the app to Applications. Apple has not checked the app, so macOS blocks it the first time. Allow it in System Settings, under Privacy & Security, with "Open Anyway".
- **Linux**, 64-bit Intel and AMD: install the `.deb` on Debian and Ubuntu. Elsewhere, make the `.AppImage` executable with `chmod +x` and run it.

## Setup

[mise](https://mise.jdx.dev) installs everything, in the versions this project uses. [Install it and activate it in your shell](https://mise.jdx.dev/getting-started.html), then run this in the repository:

```bash
mise trust && mise bootstrap
```

On Debian and Ubuntu, that includes [Tauri's system libraries](https://v2.tauri.app/start/prerequisites/), and asks before installing them. Elsewhere, install those yourself first. If you only need the web app, leave them out with `mise bootstrap --skip packages`. If your own mise configuration has a `[bootstrap]` section, this applies it too.

Where a host is blocked, as in many cloud sessions, `scripts/setup-without-mise.sh` installs the same tools from crates.io, npm and apt. It needs Node.js, pnpm and rustup.

From then on, [Mask](https://github.com/jacobdeichert/mask) runs everything, so there is no need to remember what uses pnpm and what uses Cargo:

```bash
mask dev desktop
```

`mask dev` runs the app in a browser, without Tauri. Open http://localhost:5173/?mock=freetube there, because a browser cannot reach FreeTube. `mask --help` lists all commands, and [maskfile.md](maskfile.md) shows what each one runs. [AGENTS.md](AGENTS.md) explains how to add a feature.

## Working with agents

```bash
mask agent claude
```

This runs an agent in a sandbox, on macOS and Linux. It can edit the project, run its tests, install packages and read documentation. It cannot reach other websites, read your SSH keys, use the logins that Git, `gh` and npm saved, or see secrets that [.env.schema](.env.schema) describes. So it has nothing to push or publish with. Any agent works: `mask agent codex`, `mask agent opencode`, `mask agent pi`. Install the agent yourself first.

- [fence.jsonc](fence.jsonc) holds the limits. Add websites there.
- `mask sandbox` checks that it works on your computer. On Ubuntu 24.04 and later, AppArmor may first need [permission for it](https://github.com/fencesandbox/fence/blob/main/docs/troubleshooting.md).
- `mask env` says which environment variables are missing or wrong. Put your values in `.env.local`.

What it does not cover: an agent can read most other files in your home folder, and environment variables that `.env.schema` does not mention. A token there, or in the address of a Git remote, still works. The code it writes also runs without limits once you run it yourself, so look at the changes first.

## How it is built

```text
crates/core      reads the text of FreeTube's file, plans changes, and says what to append
crates/freetube  finds the file, reads it, and adds to it while FreeTube is closed
crates/cli       command-line interface to the core
crates/storage   key-value storage for what is not saved yet, as a JSON file or SQLite
crates/desktop   Tauri shell around them
crates/env       environment variables, generated from .env.schema
crates/wasm      the core as WebAssembly, for tests and development in a browser
web              Svelte single-page app
openspec         what the app does, and the changes in progress
docs             how documentation works, and why things are built this way
skill-library    skills for agents, to pick from. Inactive until copied
```

[AGENTS.md](AGENTS.md) explains how to work on it, and [docs/README.md](docs/README.md) how changes are documented. Versioned releases are prepared but switched off: see [the draft workflow](.github/drafts/release.yml).

---

Made from [a template](https://github.com/AJayClauGermany/rust-tauri-svelte-template), as it was on 2026-12-29. [Its changelog](https://github.com/AJayClauGermany/rust-tauri-svelte-template/blob/main/CHANGELOG.md) says what has been fixed since.
