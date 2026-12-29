# Report

## What is wrong

The app was made from a template, and has the same problems that were since fixed there. Its changelog lists them:

- If Rust crashes while the app reads FreeTube's file, "Loading…" stays forever. If it crashes later, a click seems to do nothing.
- Half an emoji in the name of a profile is such a crash. JavaScript allows it in text, Rust does not.
- On Linux, the program is called `app-desktop`, like that of every other app from the template. Two of them cannot be installed at once. Menus describe it as "Tauri shell around app-core."
- The icon is the one of the template.
- The tests of the desktop app fail with WebKitGTK 2.54 and later.
- Nothing notices broken links in documents, and finishing a change breaks them.
- `AGENTS.md` is too long to be read with care, and the records of changes start with four of the template.

## Expected

For crashes: not specified. The app should say so, and let people try again. DATA-002 already makes sure that trying again does no damage.

The rest is maintenance.

## Reproduce

This test was written for it, and fails before the fix because "Loading…" stays:

```bash
pnpm --filter web test Profiles
```

```text
× says so after a crash, and lets people try again
```
