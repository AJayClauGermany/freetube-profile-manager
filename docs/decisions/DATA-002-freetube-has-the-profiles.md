---
id: DATA-002
title: FreeTube has the profiles, and this app only plans changes
domain: data
rules: false
files: ["crates/core/**", "crates/freetube/**"]
---

## Context

FreeTube keeps profiles in `profiles.db`, a NeDB file with one JSON document in each line. It reads the file when it starts, and appends a line for each change. When its window closes, it writes the whole file again from memory. We tried this with FreeTube 0.26.1: a line that another program appended meanwhile was gone after closing the window. A line appended while it was closed was there after the next start.

Someone may change profiles in FreeTube and here, in any order. FreeTube must never lose a change to this.

## Decision

FreeTube's file is the only place that says which channel is in which profile. This app never keeps a copy of that.

- It keeps a plan: for each changed channel, the profiles it was in and those it should be in. The plan is laid over the file each time the file is read.
- If a channel is no longer in the profiles that the plan started from, FreeTube changed it. The plan for that channel is dropped, and the app says so.
- It only writes while FreeTube is closed, and only if the file is still the one that the plan was laid over.
- It only appends lines, as FreeTube does, with everything in them that it does not know. It copies the file first.

## Instead of

- **A database of our own that is synchronised.** Two places then have to agree, and someone has to decide which is right.
- **Writing while FreeTube is open.** FreeTube undoes it without a word.
- **Comparing whole profiles instead of channels.** Subscribing to one channel in FreeTube would then drop every planned change to that profile.
- **FreeTube's own import.** It only adds channels to profiles and never removes them, so nothing can be moved.
- **Replacing the file.** A mistake could then damage profiles that nobody wanted to change.

## Consequences

- FreeTube has to be closed to save. The app cannot close it, and says when it is open.
- Whether FreeTube is open is found out from the names of running programs. If FreeTube starts in the moment between that check and the write, the change is lost, but nothing of FreeTube's is.
- If FreeTube changes its format, reading fails with an error instead of guessing.
- Reconsider if FreeTube gets a way for other programs to change profiles while it is open.

## Enforced by

- `crates/core/src/review.rs` has tests for changes on both sides, and for what is appended.
- `crates/freetube/src/file.rs` has tests that a changed file is left alone, and that lines are only added.
- `deny.toml` lets only the desktop app use `app-freetube`.
