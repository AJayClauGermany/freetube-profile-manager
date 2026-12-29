//! The text of FreeTube's `profiles.db`.
//!
//! FreeTube stores profiles with NeDB: one JSON document in each line. It never edits a line, but
//! appends the new version of a document, so the last line about a profile counts. When FreeTube
//! starts or its window closes, it writes the file again without the outdated lines.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::ProfilesError;

/// The profile that FreeTube calls "All Channels". It has every subscription.
const MAIN_PROFILE: &str = "allChannels";

/// Identifies a channel, as on YouTube.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct ChannelId(pub(crate) String);

/// Identifies a profile in FreeTube.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct ProfileId(pub(crate) String);

/// A channel as FreeTube stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct StoredChannel {
    pub(crate) id: ChannelId,
    #[serde(default)]
    pub(crate) name: String,
    /// Kept as it is, such as the thumbnail.
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// A profile as FreeTube stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredProfile {
    #[serde(rename = "_id")]
    pub(crate) id: ProfileId,
    pub(crate) name: String,
    pub(crate) bg_color: String,
    pub(crate) text_color: String,
    pub(crate) subscriptions: Vec<StoredChannel>,
    /// Kept as it is. FreeTube has no other fields today, but may get some.
    #[serde(flatten)]
    pub(crate) rest: Map<String, Value>,
}

/// What FreeTube knows: every subscription, and which profiles have it.
#[derive(Debug)]
pub(crate) struct Library {
    pub(crate) channels: BTreeMap<ChannelId, StoredChannel>,
    /// All but the main profile, which has every channel anyway.
    pub(crate) profiles: BTreeMap<ProfileId, StoredProfile>,
}

impl Library {
    /// Reads the file the way FreeTube does, including that it skips lines that are not JSON.
    pub(crate) fn parse(text: &str) -> Result<Self, ProfilesError> {
        let mut documents = BTreeMap::new();
        for (line, content) in (1_u32..).zip(text.split('\n')) {
            let Ok(document) = serde_json::from_str::<Value>(content) else {
                continue;
            };
            // NeDB also has lines about itself, without an ID.
            let Some(id) = document.get("_id").and_then(Value::as_str) else {
                continue;
            };
            let id = ProfileId(id.to_owned());
            if document.get("$$deleted") == Some(&Value::Bool(true)) {
                documents.remove(&id);
            } else {
                documents.insert(id, (line, document));
            }
        }

        let mut profiles = BTreeMap::new();
        for (id, (line, document)) in documents {
            // Guessing what an unknown format means could damage the profile when it is saved.
            let Ok(profile) = serde_json::from_value::<StoredProfile>(document) else {
                return Err(ProfilesError::UnknownFormat { line });
            };
            profiles.insert(id, profile);
        }
        let main = profiles
            .remove(&ProfileId(MAIN_PROFILE.to_owned()))
            .ok_or(ProfilesError::NoProfiles)?;

        // FreeTube adds each subscription to the main profile. Its version is the one to copy.
        let mut channels = BTreeMap::new();
        for channel in profiles
            .values()
            .flat_map(|profile| &profile.subscriptions)
            .chain(&main.subscriptions)
        {
            channels.insert(channel.id.clone(), channel.clone());
        }
        Ok(Self { channels, profiles })
    }

    /// The profiles that each channel is in, apart from the main one.
    pub(crate) fn memberships(&self) -> BTreeMap<ChannelId, BTreeSet<ProfileId>> {
        let mut memberships: BTreeMap<_, BTreeSet<_>> = self
            .channels
            .keys()
            .map(|channel| (channel.clone(), BTreeSet::new()))
            .collect();
        for (id, profile) in &self.profiles {
            for channel in &profile.subscriptions {
                memberships
                    .entry(channel.id.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        memberships
    }
}
