# Proposal

## Why

Someone with many subscriptions needs several FreeTube profiles: some for topics, and enough small ones that FreeTube still asks YouTube directly instead of using RSS. FreeTube shows one profile at a time, so nobody can see which channel is where, or which one was forgotten.

## What Changes

- See every channel and every profile in one table, and add or remove a channel with one click.
- Find channels that are in no topic yet, in one profile, not in one, or in no profile that is small enough.
- Move several channels to another profile at once.
- Keep profiles apart, so that a channel can only be in one of them.
- Spread all channels alphabetically over new profiles that are small enough.
- Plan all this at any time, and save it to FreeTube while it is closed.
- **BREAKING**: the example feature that greets people is gone, with its terminal interface. So is `mask eject`, whose files called it.

## Left out

- Unsubscribing, and renaming or deleting profiles. FreeTube does that well.
- The web app. A browser cannot reach FreeTube's file, and says so.
- The portable version of FreeTube, which keeps its file next to the program.
- Pictures of channels. Loading them would tell YouTube who is subscribed to what.

## Question

What happens to changes in FreeTube's file while FreeTube is open, and can both programs change profiles without losing anything?

## Capabilities

- New: `profiles`, seeing and changing which channel is in which profile, and saving that to FreeTube.
- Changed: `greeting` is removed.
