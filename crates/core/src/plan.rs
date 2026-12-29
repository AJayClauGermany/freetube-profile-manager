//! Changes that are not in FreeTube's file yet.

use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    num::NonZeroUsize,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    CHANNEL_LIMIT, ProfilesError,
    file::{ChannelId, Library, ProfileId, StoredProfile},
    order::sort_key,
};

/// Background and text of new profiles. Some of the colours that FreeTube offers.
const COLORS: [(&str, &str); 8] = [
    ("#2962FF", "#FFFFFF"),
    ("#00BFA5", "#FFFFFF"),
    ("#FF6D00", "#000000"),
    ("#AA00FF", "#FFFFFF"),
    ("#00C853", "#FFFFFF"),
    ("#C51162", "#FFFFFF"),
    ("#FFAB00", "#000000"),
    ("#0091EA", "#FFFFFF"),
];

/// Something to change about the profiles. What it names but FreeTube no longer has is ignored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Change {
    /// Put channels in a profile, and take them out of profiles that are kept apart from it.
    Put {
        /// The channels.
        channels: Vec<ChannelId>,
        /// Where they go.
        profile: ProfileId,
    },
    /// Take channels out of a profile. They stay subscribed.
    Take {
        /// The channels.
        channels: Vec<ChannelId>,
        /// Where they are.
        profile: ProfileId,
    },
    /// Add an empty profile.
    Create {
        /// What to call it.
        name: String,
    },
    /// Spread all channels alphabetically over as many profiles as that takes.
    Spread,
    /// Allow each channel in only one of these profiles from now on.
    KeepApart {
        /// The profiles, at least two.
        profiles: Vec<ProfileId>,
    },
    /// Forget that these profiles are kept apart.
    AllowTogether {
        /// The profiles, as they were given to `KeepApart`.
        profiles: Vec<ProfileId>,
    },
    /// Leave channels as they are in FreeTube.
    Revert {
        /// The channels.
        channels: Vec<ChannelId>,
    },
    /// Leave everything as it is in FreeTube.
    RevertAll,
}

/// Which profiles a channel should be in, and which it was in when that was decided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Move {
    name: String,
    before: BTreeSet<ProfileId>,
    after: BTreeSet<ProfileId>,
}

/// A profile that FreeTube does not have yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NewProfile {
    pub(crate) name: String,
    pub(crate) background: String,
    pub(crate) text: String,
}

/// Everything that this app remembers. It never repeats what FreeTube's file says, only how that
/// should differ.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Plan {
    created: BTreeMap<ProfileId, NewProfile>,
    moves: BTreeMap<ChannelId, Move>,
    apart: Vec<BTreeSet<ProfileId>>,
}

/// A [`Plan`] that fits what FreeTube has now.
#[derive(Debug)]
pub(crate) struct Draft<'a> {
    pub(crate) library: &'a Library,
    memberships: BTreeMap<ChannelId, BTreeSet<ProfileId>>,
    plan: Plan,
}

impl<'a> Draft<'a> {
    /// Lays the plan over what FreeTube has now, which wins: if FreeTube changed which profiles a
    /// channel is in since the plan was made, the plan for that channel is dropped. Also returns the
    /// names of those channels.
    pub(crate) fn new(library: &'a Library, mut plan: Plan) -> (Self, Vec<String>) {
        plan.created
            .retain(|id, _| !library.profiles.contains_key(id));
        let is_known =
            |id: &ProfileId| library.profiles.contains_key(id) || plan.created.contains_key(id);

        let memberships = library.memberships();
        let mut overridden = Vec::new();
        plan.moves.retain(|channel, planned| {
            let now = memberships.get(channel);
            if now == Some(&planned.after) {
                return false; // Saved, or done in FreeTube as well.
            }
            let still_fits = now == Some(&planned.before) && planned.after.iter().all(is_known);
            if !still_fits {
                overridden.push(planned.name.clone());
            }
            still_fits
        });

        for group in &mut plan.apart {
            group.retain(is_known);
        }
        plan.apart.retain(|group| group.len() > 1);
        let draft = Self {
            library,
            memberships,
            plan,
        };
        (draft, overridden)
    }

    pub(crate) const fn plan(&self) -> &Plan {
        &self.plan
    }

    pub(crate) const fn created(&self) -> &BTreeMap<ProfileId, NewProfile> {
        &self.plan.created
    }

    pub(crate) fn apart(&self) -> &[BTreeSet<ProfileId>] {
        &self.plan.apart
    }

    /// ID and name of every profile, including new ones.
    pub(crate) fn names(&self) -> impl Iterator<Item = (&ProfileId, &str)> {
        let existing = self.library.profiles.iter();
        let created = self.plan.created.iter();
        existing
            .map(|(id, profile)| (id, profile.name.as_str()))
            .chain(created.map(|(id, profile)| (id, profile.name.as_str())))
    }

    /// The profiles that each channel is in now, and those it should be in.
    pub(crate) fn channels(
        &self,
    ) -> impl Iterator<Item = (&ChannelId, &BTreeSet<ProfileId>, &BTreeSet<ProfileId>)> {
        self.memberships.iter().map(|(channel, now)| {
            let planned = self.plan.moves.get(channel);
            (channel, now, planned.map_or(now, |planned| &planned.after))
        })
    }

    /// The profiles that must not have a channel if `profile` has it.
    pub(crate) fn rivals(&self, profile: &ProfileId) -> BTreeSet<ProfileId> {
        let spread = self.spread_profiles().into_values().collect();
        self.plan
            .apart
            .iter()
            .chain([&spread])
            .filter(|group| group.contains(profile))
            .flatten()
            .filter(|rival| *rival != profile)
            .cloned()
            .collect()
    }

    pub(crate) fn apply(&mut self, change: Change) -> Result<(), ProfilesError> {
        match change {
            Change::Put { channels, profile } => {
                if self.names().any(|(id, _)| *id == profile) {
                    let rivals = self.rivals(&profile);
                    self.edit(&channels, |profiles| {
                        profiles.retain(|other| !rivals.contains(other));
                        profiles.insert(profile.clone());
                    });
                }
            }
            Change::Take { channels, profile } => {
                self.edit(&channels, |profiles| {
                    profiles.remove(&profile);
                });
            }
            Change::Create { name } => {
                self.create(&name)?;
            }
            Change::Spread => self.spread()?,
            Change::KeepApart { profiles } => {
                // Those that all channels are spread over have a rule of their own.
                let spread: BTreeSet<_> = self.spread_profiles().into_values().collect();
                let mut group: BTreeSet<_> = profiles.into_iter().collect();
                group.retain(|profile| {
                    !spread.contains(profile) && self.names().any(|(id, _)| id == profile)
                });
                if group.len() > 1 && !self.plan.apart.contains(&group) {
                    self.plan.apart.push(group);
                }
            }
            Change::AllowTogether { profiles } => {
                let group = profiles.into_iter().collect();
                self.plan.apart.retain(|other| *other != group);
            }
            Change::Revert { channels } => {
                for channel in &channels {
                    self.plan.moves.remove(channel);
                }
            }
            Change::RevertAll => {
                self.plan.moves.clear();
                self.plan.created.clear();
                // Rules may name profiles that are gone now.
                let plan = std::mem::take(&mut self.plan);
                (*self, _) = Self::new(self.library, plan);
            }
        }
        Ok(())
    }

    /// Changes the profiles of some channels. Forgets the plan for those that end up as they are.
    fn edit(&mut self, channels: &[ChannelId], change: impl Fn(&mut BTreeSet<ProfileId>)) {
        for id in channels {
            let (Some(before), Some(channel)) =
                (self.memberships.get(id), self.library.channels.get(id))
            else {
                continue;
            };
            let planned = self.plan.moves.remove(id);
            let mut after = planned.map_or_else(|| before.clone(), |planned| planned.after);
            change(&mut after);
            if after != *before {
                let planned = Move {
                    name: channel.name.clone(),
                    before: before.clone(),
                    after,
                };
                self.plan.moves.insert(id.clone(), planned);
            }
        }
    }

    fn create(&mut self, name: &str) -> Result<ProfileId, ProfilesError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProfilesError::EmptyName);
        }
        if self
            .names()
            .any(|(_, other)| sort_key(other) == sort_key(name))
        {
            return Err(ProfilesError::NameTaken);
        }
        // Not counted up: FreeTube overwrites a profile with the same ID when it imports profiles
        // from another computer.
        let id = ProfileId(Uuid::new_v4().simple().to_string());
        let (background, text) = COLORS
            .into_iter()
            .cycle()
            .nth(self.names().count())
            .unwrap_or_default();
        let profile = NewProfile {
            name: name.to_owned(),
            background: background.to_owned(),
            text: text.to_owned(),
        };
        self.plan.created.insert(id.clone(), profile);
        Ok(id)
    }

    /// The profiles made by [`Change::Spread`], by their number. Only their names say so, so they are
    /// still found after FreeTube changed them, or on another computer.
    pub(crate) fn spread_profiles(&self) -> BTreeMap<usize, ProfileId> {
        self.names()
            .filter_map(|(id, name)| {
                let number = name.strip_prefix(SPREAD_PREFIX)?.parse().ok()?;
                Some((number, id.clone()))
            })
            .collect()
    }

    fn spread(&mut self) -> Result<(), ProfilesError> {
        let mut channels: Vec<_> = self.library.channels.values().collect();
        channels.sort_by_cached_key(|channel| (sort_key(&channel.name), &channel.id));
        let channels: Vec<_> = channels
            .into_iter()
            .map(|channel| channel.id.clone())
            .collect();

        let mut profiles = self.spread_profiles();
        // Those that exist are all used, because an empty one would be of no use.
        let needed = parts_for(channels.len()).max(profiles.len());
        for number in 1_usize.. {
            if profiles.len() >= needed {
                break;
            }
            if let Entry::Vacant(entry) = profiles.entry(number) {
                entry.insert(self.create(&format!("{SPREAD_PREFIX}{number}"))?);
            }
        }

        let Some(parts) = NonZeroUsize::new(profiles.len()) else {
            return Ok(());
        };
        let mut rest = channels.as_slice();
        for (size, profile) in part_sizes(channels.len(), parts).zip(profiles.into_values()) {
            let (part, others) = rest.split_at_checked(size).unwrap_or((rest, &[]));
            rest = others;
            self.apply(Change::Put {
                channels: part.to_vec(),
                profile,
            })?;
        }
        Ok(())
    }
}

/// How profiles made by [`Change::Spread`] are called, before their number.
const SPREAD_PREFIX: &str = "A–Z ";

/// How many profiles it takes to stay within the limit.
const fn parts_for(channels: usize) -> usize {
    channels.div_ceil(CHANNEL_LIMIT)
}

/// Sizes that differ by at most one, so each profile has the same room for new channels.
fn part_sizes(channels: usize, parts: NonZeroUsize) -> impl Iterator<Item = usize> {
    let size = channels / parts;
    let larger = channels % parts;
    (0..parts.get()).map(move |part| size.saturating_add(usize::from(part < larger)))
}

impl NewProfile {
    pub(crate) fn stored(&self, id: &ProfileId) -> StoredProfile {
        StoredProfile {
            id: id.clone(),
            name: self.name.clone(),
            bg_color: self.background.clone(),
            text_color: self.text.clone(),
            subscriptions: Vec::new(),
            rest: serde_json::Map::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tries every number of channels up to 5000, more than anyone can look at, which makes it a proof
    // for those. See GEN-006.
    #[test]
    fn parts_hold_every_channel_and_stay_within_the_limit() {
        for channels in 1..=5000 {
            let needed = parts_for(channels);
            for extra in 0..3 {
                let parts = NonZeroUsize::new(needed + extra).unwrap();
                let sizes: Vec<_> = part_sizes(channels, parts).collect();
                assert_eq!(sizes.len(), parts.get());
                assert_eq!(sizes.iter().sum::<usize>(), channels);
                assert!(sizes.iter().all(|size| *size <= CHANNEL_LIMIT));
            }
        }
    }
}
