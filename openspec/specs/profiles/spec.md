# profiles Specification

## Purpose

Shows which channels are in which FreeTube profiles, changes that, and saves it to FreeTube, which always has the last word.

## Requirements

### Requirement: Show channels and profiles

The app SHALL show every channel that FreeTube is subscribed to, in alphabetical order, with the profiles it is in, and how many channels each profile has. It leaves out "All Channels", which has all of them.

#### Scenario: A channel in one of two profiles

- **WHEN** FreeTube has the profiles Music and News, and "Ada" is only in Music
- **THEN** the row of "Ada" is ticked for Music and not for News

#### Scenario: Order

- **WHEN** the channels are "zebra", "Éclair", "Part 10", "eagle" and "Part 2"
- **THEN** they are shown as "eagle", "Éclair", "Part 2", "Part 10", "zebra"

### Requirement: Narrow down channels

The app SHALL show only channels whose name contains what is searched for, and only those that are in a profile, not in a profile, in no topic yet, in no profile that is small enough, in profiles that are kept apart, or not saved yet, as chosen.

#### Scenario: What is missing from a topic

- **WHEN** someone chooses "Not in Music" and searches for "records"
- **THEN** only channels with "records" in their name that are not in Music are shown

### Requirement: Change profiles

The app SHALL add channels to a profile, remove them, move them from one profile to another, and create profiles. Channels stay subscribed. All of this is planned first, and can be undone for one channel or altogether.

#### Scenario: Move

- **WHEN** someone selects "Amber Kitchen" in Cooking and moves it to Making
- **THEN** it is in Making and not in Cooking

#### Scenario: Undo

- **WHEN** someone adds "Ada" to Music and then undoes the change
- **THEN** nothing is left to save

#### Scenario: Names

- **WHEN** someone creates a profile without a name, or "music" while there is "Music"
- **THEN** the app says why that is not possible

### Requirement: Keep profiles apart

The app SHALL let someone name profiles that must not share a channel. Adding a channel to one of them removes it from the others. Channels that are already in several stay there and are marked.

#### Scenario: Add to the other one

- **WHEN** Music and Podcasts are kept apart, "Ada" is in Music and News, and someone adds it to Podcasts
- **THEN** "Ada" is in Podcasts and News

#### Scenario: Already in both

- **WHEN** "Ada" is in Music and Podcasts, and someone chooses to keep them apart
- **THEN** "Ada" stays in both, and both are marked

### Requirement: Cover every channel

The app SHALL spread all channels alphabetically over profiles named "A–Z 1", "A–Z 2" and so on, with at most 124 channels in each and about the same number in all. It uses those that exist before it creates more. It says how many channels are in no profile with at most 124 channels.

#### Scenario: 300 channels

- **WHEN** someone with 300 channels makes A–Z profiles
- **THEN** there are three with 100 channels each, and topics stay as they are

#### Scenario: Too large

- **WHEN** a channel is only in a profile with 125 channels
- **THEN** the app counts it as not covered

#### Scenario: After subscribing to more

- **WHEN** "A–Z 1" and "A–Z 2" exist, and someone updates them for 200 channels
- **THEN** both have 100 channels, and there is no "A–Z 3"

### Requirement: Save to FreeTube

The app SHALL save planned changes to FreeTube's own file while FreeTube is closed. It changes only the profiles concerned, keeps everything it does not know, and copies the file first. Until then it remembers the changes, also after a restart.

#### Scenario: FreeTube is closed

- **WHEN** someone adds "Ada" to Music and saves
- **THEN** FreeTube shows "Ada" in Music after its next start

#### Scenario: FreeTube is open

- **WHEN** someone saves while FreeTube is open
- **THEN** the app asks to close it, the file stays as it was, and the changes are still planned

#### Scenario: Restart

- **WHEN** someone plans a change and restarts the app
- **THEN** the change is still planned

### Requirement: FreeTube wins

The app SHALL drop a planned change to a channel if FreeTube changed the profiles of that channel, unsubscribed from it, or deleted a profile it was to go to. It names the channel, and keeps all other changes.

#### Scenario: Both change the same channel

- **WHEN** someone plans to add "Ada" and "Bob" to News, then adds "Ada" to Tech in FreeTube
- **THEN** "Ada" is in Tech and not in News, the app names "Ada", and "Bob" is still planned for News

#### Scenario: Right before saving

- **WHEN** FreeTube changes its file after the app has read it, and someone saves
- **THEN** nothing is saved, and the app shows the changes on top of what FreeTube has now

### Requirement: Refuse what is unclear

The app SHALL change nothing if it does not find FreeTube's file, cannot read it, or does not understand a profile in it. It says which of these it is. In a browser, it says that only the desktop app can do this.

#### Scenario: Unknown format

- **WHEN** line 3 of the file has a profile without a name
- **THEN** the app names line 3, and offers nothing to change

#### Scenario: No FreeTube

- **WHEN** FreeTube was never started on this computer
- **THEN** the app says where it looked for the file

### Requirement: Say so after a crash

The app SHALL say so when something fails because of a bug, and SHALL let people try again. What was planned stays planned.

#### Scenario: While reading

- **WHEN** reading FreeTube's file crashes
- **THEN** the app says "Something went wrong. Please try again." and offers to try again

#### Scenario: While saving

- **WHEN** someone saves a change and that crashes
- **THEN** the app says "Something went wrong. Please try again.", and the change is still planned

#### Scenario: Half an emoji

- **WHEN** someone creates a profile whose name ends in half an emoji
- **THEN** the profile is created, with "�" in its place
