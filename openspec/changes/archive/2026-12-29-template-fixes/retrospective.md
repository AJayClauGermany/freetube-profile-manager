# Retrospective

## Cause

- The planner handled only the errors that types describe. A crash ended the Effect with a defect, and nothing changed the state from "loading" again.
- The template gave its own names to the program, its description and the icon, and nothing said that they were left.

## Why nothing caught it

- No mock crashed.
- The contract only sent valid text. The fix in the template assumed that browsers replace half an emoji. They do that for plain text, but not inside a `Change`, which reaches WebAssembly as JSON.
- `app-desktop` cannot be seen until someone installs a second app, or looks into the menu.

## What we changed

- Every step of the planner goes through one place, which now also turns crashes into a problem. `describe` does not compile if one has no text.
- The contract creates a profile with half an emoji, and stores any text, on every platform.
- Links are checked by a rule.
- `README.md` says from which day the template is, and links to its changelog.

Left out: Nix instead of mise, which is optional, and random steps in the tests of storage, which the changelog does not ask for.

## Specs and decisions

Corrected. The spec said nothing about crashes.
