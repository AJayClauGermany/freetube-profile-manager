## ADDED Requirements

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
