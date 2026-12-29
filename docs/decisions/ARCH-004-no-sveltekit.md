---
id: ARCH-004
title: Plain Svelte, because Rust is the backend
domain: architecture
rules: false
supersedes: ARCH-003
files: ["web/**"]
---

## Context

This repository started as a template that could become a Tauri app, a Rust project or a web project. [ARCH-003](superseded/ARCH-003-sveltekit-only-without-rust.md) gave each its own backend. It is now a Tauri app, and what turned it into the others only worked with the example feature.

## Decision

Svelte shows the interface, and Rust does everything else. `web` is plain Svelte, built by Vite. `mask eject` and its files are gone, and so is the terminal interface of the example.

## Instead of

- **Keeping `mask eject`.** It copies files that call the example feature. Each new feature would need three more versions that nobody uses.
- **SvelteKit.** Its server code can never run in a Tauri app, which raises the question of where logic belongs.

## Consequences

- There is no router. Add one once there are addresses worth having.
- The service worker gets its list of files from `web/scripts/service-worker.ts`.

## Enforced by

- `web/package.json` does not contain SvelteKit, so importing it fails.
