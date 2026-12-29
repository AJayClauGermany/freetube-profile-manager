# Testing

`AGENTS.md` lists the ways to keep something from going wrong, from types to end-to-end tests, and says to use the first that works. This is how to use the ones that need more words.

## Property tests

For what must always hold, but has too many inputs to try or prove: text, lists, and actions in any order. They try random inputs, and show the one that failed.

- In TypeScript, `it.prop` from `@effect/vitest`. The contract in `web/src/lib/platform/contract.ts` checks any text the same way.
- In Rust, `proptest`. The template tests [its storage](https://github.com/AJayClauGermany/rust-tauri-svelte-template/blob/main/crates/storage/src/lib.rs) with it: it does the same random steps to the store and to a map.

Random inputs only find what they are likely to reach. Break the code on purpose and see the property fail, several times. If it does not, make inputs that collide more often, such as few different keys, or longer lists of actions.

A failing test prints how to repeat it: a `Replay` value in TypeScript, for `arbitrary: { replay }`, and a file in `proptest-regressions` in Rust, which you commit.

## Snapshots of components

For the few states that a person should look at, such as each scenario in `web/src/lib/mocks`. `toMatchAriaInlineSnapshot` shows what a screen reader finds, instead of classes:

```ts
it("says that browsers cannot do it", async () => {
  const { container } = render(Root, { component: Profiles, platform: WebPlatform });
  await screen.findByRole("alert");
  expect(container).toMatchAriaInlineSnapshot();
});
```

The first run fills it in. After an intended change, update them with `pnpm --filter web test -u`, and review the difference like code. A snapshot that nobody reads proves nothing.

## Snapshots in Rust

[insta](https://insta.rs) does the same for what a program prints or draws. Nothing uses it yet. Update them with `INSTA_UPDATE=always cargo nextest run`.

## End-to-end tests

They are slow, and break for reasons that have nothing to do with the app. Two things are worth one:

- **A bug that happened.** Reproduce it first and see the test fail. Say in a comment what went wrong.
- **What no other test reaches, and would do damage.** This app writes to the file of another program, so `crates/desktop/e2e` saves to a real one, before anyone has lost theirs.

Other new features need none, because `contract.ts` already covers the way from the page to what is behind it.

## Would the tests notice?

`mask mutants` makes small mistakes in the core on purpose, and lists the ones that no test caught. Run it after larger changes, not every time.
