# Tasks

## 1. Read and plan

- [x] 1.1 Read FreeTube's file, and refuse what is unclear. Unit tests in `review.rs`.
- [x] 1.2 Plan changes, keep profiles apart, and undo. Unit tests in `review.rs`, for each example in the specs.
- [x] 1.3 Let FreeTube win for each channel. Unit tests change both sides.
- [x] 1.4 Spread channels. A test tries every number of channels up to 5000, which proves the sizes for those.
- [x] 1.5 Replace `greet` in the CLI with a list of profiles. Its tests run the real program.

## 2. Reach FreeTube

- [x] 2.1 Find, read and append to the file. Unit tests in `file.rs`, also for a file that changed.
- [x] 2.2 Notice that FreeTube is open. A unit test for names, and tried with the real FreeTube.
- [x] 2.3 Add the `FreeTube` service. The contract passes in the browser and in the desktop app.

## 3. Show it

- [x] 3.1 Show the table, filters, selection, rules and messages. Component tests cover the examples in the specs that need the interface.
- [x] 3.2 Plan, restart and save in the real desktop app. The end-to-end test replaces the one of the example.
- [x] 3.3 Save to a file that the real FreeTube then opens.

## 4. No longer a template

- [x] 4.1 Remove the example, its terminal interface and `mask eject`. `mask check` passes.
- [x] 4.2 Name the app, and describe it in README.md and AGENTS.md.
