# Design

## Approach

`crates/core` turns values into values. `file.rs` reads the text of FreeTube's file the way FreeTube does. `plan.rs` holds what should change, and drops what FreeTube changed since. `review.rs` describes the result for the frontend, and says which lines to append.

`crates/freetube` finds the file, reads it, notices whether FreeTube is open, and appends lines. It does not know what they mean. The frontend reaches it through the `FreeTube` service, which fails in browsers.

The frontend holds the text of the file and the plan, and keeps the plan in `KeyValueStore`. It reads the file again whenever the window gets the focus, because a change in FreeTube happened in another window. Saving only works if the file is still the one the plan was laid over. Otherwise the plan is laid over the new one, and the user has another look.

The alphabetical profiles are recognised by their names, "A–Z 1" and so on. So nothing about them has to be kept, and they still work after FreeTube changed them. Each channel can only be in one of them.

## Tried

With FreeTube 0.26.1 on Linux, and its source code from 0.20 to 0.26.

- **Does FreeTube keep what others write while it is open?** No. A line that we appended was gone after closing its window. So the app refuses to save then.
- **Does it accept appended lines while it is closed?** Yes. After the next start they were in the file, which FreeTube had tidied up. So there is no need to replace the file.
- **Where is the limit?** FreeTube 0.23 and 0.24 switch to RSS at 125 channels or more, so 124 is the most. Since 0.25, there is no limit: it loads 80 channels at a time.
- **Do both programs work together?** We opened a file with 720 channels and 8 profiles in FreeTube and in the desktop app. Saving failed with an explanation, and the file stayed as it was. After closing FreeTube, saving worked. FreeTube then had all six new profiles of 120 channels, also after closing it again.
- **Is a table of 720 channels and 14 profiles fast enough?** A click took 150 ms in the development build of the desktop app, and 100 ms in Chromium. So the table shows all rows, without the effort of drawing only the visible ones.

## Decisions

- [DATA-002](../../../../docs/decisions/DATA-002-freetube-has-the-profiles.md): FreeTube has the profiles, and this app only plans changes.
- [ARCH-004](../../../../docs/decisions/ARCH-004-no-sveltekit.md): plain Svelte, without `mask eject`.
- All alphabetical profiles get the same number of channels, instead of filling each up. New subscriptions then have room.
- The alphabetical profiles have every channel, also those in a topic. Together, they then replace "All Channels".
- Profiles that already share channels when they are to be kept apart stay as they are, and the table marks them. Only the user knows where a channel belongs.
- New profiles get random IDs. FreeTube replaces a profile with the same ID when it imports profiles from another computer.

## Risks

- **FreeTube may be open under another name.** Then saving works, but FreeTube undoes it. The changes would be missing the next time.
- **FreeTube may change its format.** The app then says which line it does not understand, and saves nothing.
- **Only tried on Linux.** CI compiles the app for macOS and Windows. The paths there follow Electron's conventions, and nobody has tried them.

## Open questions

None
