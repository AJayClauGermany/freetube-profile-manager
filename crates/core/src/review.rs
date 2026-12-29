//! What the frontend shows, and what goes back to FreeTube.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    CHANNEL_LIMIT,
    file::{ChannelId, Library, ProfileId},
    order::sort_key,
    plan::{Change, Draft, Plan},
};

/// A channel, and the profiles it is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    /// Identifies it.
    pub id: ChannelId,
    /// Its name.
    pub name: String,
    /// The profiles it is in, including changes that are not saved. Leaves out "All Channels".
    pub profiles: Vec<ProfileId>,
    /// The profiles it is in according to FreeTube.
    pub saved: Vec<ProfileId>,
    /// Those of `profiles` that are kept apart, but both have it.
    pub clashes: Vec<ProfileId>,
    /// Whether a profile that is not too large has it.
    pub is_covered: bool,
}

/// A profile, without its channels. "All Channels" is not one, because it cannot be changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Identifies it.
    pub id: ProfileId,
    /// Its name.
    pub name: String,
    /// Its colour in FreeTube, for CSS.
    pub color: String,
    /// How many channels it has, including changes that are not saved.
    pub size: u32,
    /// Whether FreeTube does not have it yet.
    pub is_new: bool,
    /// Whether it is one of those that all channels are spread over.
    pub is_spread: bool,
}

/// FreeTube's profiles with the changes that are not saved yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Review {
    /// Pass this to the next call, and keep it. Only this crate knows what it means.
    pub plan: String,
    /// Every channel, in alphabetical order.
    pub channels: Vec<Subscription>,
    /// Every profile, in alphabetical order. Those that all channels are spread over come last.
    pub profiles: Vec<Profile>,
    /// Which profiles are kept apart, apart from those that all channels are spread over.
    pub apart: Vec<Vec<ProfileId>>,
    /// Most channels that a profile should have.
    pub limit: u32,
    /// The names of channels whose planned change was dropped, because FreeTube changed them too.
    pub overridden: Vec<String>,
}

/// Why the profiles could not be read or changed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum ProfilesError {
    /// The file has no main profile, so it is empty or not from FreeTube.
    #[error("the file has no profiles of FreeTube")]
    NoProfiles,
    /// A profile does not look as expected, maybe because FreeTube changed its format.
    #[error("line {line} has a profile in an unknown format")]
    UnknownFormat {
        /// Where it is, counted from 1.
        line: u32,
    },
    /// The plan is not one that this version made.
    #[error("the unsaved changes are damaged")]
    DamagedPlan,
    /// A new profile needs a name.
    #[error("name must not be empty")]
    EmptyName,
    /// Another profile is called the same.
    #[error("there is already a profile with this name")]
    NameTaken,
}

/// Compares FreeTube's file with the plan. An empty plan changes nothing.
///
/// # Errors
///
/// Returns an error if the file or the plan cannot be read.
///
/// # Examples
///
/// ```
/// let file = r##"{"_id":"allChannels","name":"All Channels","bgColor":"#000000","textColor":"#FFFFFF","subscriptions":[{"id":"UC1","name":"Ada","thumbnail":null}]}"##;
/// let review = app_core::review(file, "")?;
/// assert_eq!(review.channels[0].name, "Ada");
/// assert!(!review.channels[0].is_covered);
/// # Ok::<(), app_core::ProfilesError>(())
/// ```
#[tracing::instrument(skip_all)]
pub fn review(file: &str, plan: &str) -> Result<Review, ProfilesError> {
    let library = Library::parse(file)?;
    let (draft, overridden) = Draft::new(&library, read_plan(plan)?);
    Ok(describe(&draft, overridden))
}

/// Adds a change to the plan. FreeTube's file stays as it is.
///
/// # Errors
///
/// Returns an error if the file or the plan cannot be read, or if a new profile cannot have its name.
#[tracing::instrument(skip_all)]
pub fn change(file: &str, plan: &str, change: Change) -> Result<Review, ProfilesError> {
    let library = Library::parse(file)?;
    let (mut draft, overridden) = Draft::new(&library, read_plan(plan)?);
    draft.apply(change)?;
    Ok(describe(&draft, overridden))
}

/// What to append to FreeTube's file to carry out the plan. Empty if there is nothing to do.
///
/// # Errors
///
/// Returns an error if the file or the plan cannot be read.
#[tracing::instrument(skip_all)]
pub fn lines_to_save(file: &str, plan: &str) -> Result<String, ProfilesError> {
    let library = Library::parse(file)?;
    let (draft, _) = Draft::new(&library, read_plan(plan)?);

    let mut changed: BTreeMap<_, _> = draft
        .created()
        .iter()
        .map(|(id, profile)| (id.clone(), profile.stored(id)))
        .collect();
    for (channel, now, planned) in draft.channels() {
        for id in now.symmetric_difference(planned) {
            let Some(mut profile) = changed
                .remove(id)
                .or_else(|| library.profiles.get(id).cloned())
            else {
                continue;
            };
            if planned.contains(id) {
                profile
                    .subscriptions
                    .extend(library.channels.get(channel).cloned());
            } else {
                profile.subscriptions.retain(|other| other.id != *channel);
            }
            changed.insert(id.clone(), profile);
        }
    }

    let mut lines = String::new();
    for profile in changed.values() {
        lines.push_str(&to_json(profile));
        lines.push('\n');
    }
    Ok(lines)
}

fn read_plan(plan: &str) -> Result<Plan, ProfilesError> {
    if plan.is_empty() {
        return Ok(Plan::default());
    }
    serde_json::from_str(plan).or(Err(ProfilesError::DamagedPlan))
}

#[expect(
    clippy::expect_used,
    reason = "only maps with keys that are not strings cannot be JSON, and there are none"
)]
fn to_json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("should be possible in JSON")
}

fn describe(draft: &Draft<'_>, overridden: Vec<String>) -> Review {
    let mut sizes = BTreeMap::<_, usize>::new();
    for profile in draft.channels().flat_map(|(_, _, planned)| planned) {
        let size = sizes.entry(profile).or_default();
        *size = size.saturating_add(1);
    }
    let size_of = |id: &ProfileId| sizes.get(id).copied().unwrap_or_default();
    let rivals: BTreeMap<_, _> = draft
        .names()
        .map(|(id, _)| (id, draft.rivals(id)))
        .collect();
    let clashes = |id: &ProfileId, planned: &BTreeSet<ProfileId>| {
        rivals
            .get(id)
            .is_some_and(|rivals| !rivals.is_disjoint(planned))
    };

    let mut channels: Vec<_> = draft
        .channels()
        .filter_map(|(id, now, planned)| {
            Some(Subscription {
                id: id.clone(),
                name: draft.library.channels.get(id)?.name.clone(),
                profiles: planned.iter().cloned().collect(),
                saved: now.iter().cloned().collect(),
                clashes: planned
                    .iter()
                    .filter(|profile| clashes(profile, planned))
                    .cloned()
                    .collect(),
                is_covered: planned
                    .iter()
                    .any(|profile| size_of(profile) <= CHANNEL_LIMIT),
            })
        })
        .collect();
    channels.sort_by_cached_key(|channel| (sort_key(&channel.name), channel.id.clone()));

    let spread: BTreeSet<_> = draft.spread_profiles().into_values().collect();
    let mut profiles: Vec<_> = draft
        .names()
        .map(|(id, name)| {
            let existing = draft.library.profiles.get(id);
            let created = draft.created().get(id);
            Profile {
                id: id.clone(),
                name: name.to_owned(),
                color: existing
                    .map(|profile| &profile.bg_color)
                    .or_else(|| created.map(|profile| &profile.background))
                    .cloned()
                    .unwrap_or_default(),
                size: to_u32(size_of(id)),
                is_new: existing.is_none(),
                is_spread: spread.contains(id),
            }
        })
        .collect();
    profiles.sort_by_cached_key(|profile| {
        (
            profile.is_spread,
            sort_key(&profile.name),
            profile.id.clone(),
        )
    });

    Review {
        plan: to_json(draft.plan()),
        channels,
        profiles,
        apart: draft
            .apart()
            .iter()
            .map(|group| group.iter().cloned().collect())
            .collect(),
        limit: to_u32(CHANNEL_LIMIT),
        overridden,
    }
}

fn to_u32(size: usize) -> u32 {
    size.try_into().unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// A line of FreeTube's file. A channel is called like its ID.
    fn line(id: &str, name: &str, channels: &[&str]) -> String {
        let subscriptions: Vec<_> = channels
            .iter()
            .map(|channel| json!({ "id": channel, "name": channel, "thumbnail": format!("{channel}.jpg") }))
            .collect();
        let profile = json!({
            "_id": id, "name": name, "bgColor": "#123456", "textColor": "#FFFFFF",
            "subscriptions": subscriptions,
        });
        format!("{profile}\n")
    }

    fn main_profile(channels: &[&str]) -> String {
        line("allChannels", "All Channels", channels)
    }

    fn ids(names: &[&str]) -> Vec<ChannelId> {
        names
            .iter()
            .map(|name| ChannelId((*name).to_owned()))
            .collect()
    }

    fn profile(id: &str) -> ProfileId {
        ProfileId(id.to_owned())
    }

    fn put(channels: &[&str], into: &str) -> Change {
        Change::Put {
            channels: ids(channels),
            profile: profile(into),
        }
    }

    fn take(channels: &[&str], from: &str) -> Change {
        Change::Take {
            channels: ids(channels),
            profile: profile(from),
        }
    }

    /// Applies changes one after the other, as the frontend does.
    fn change_all(file: &str, changes: impl IntoIterator<Item = Change>) -> Review {
        changes
            .into_iter()
            .fold(review(file, "").unwrap(), |last, next| {
                change(file, &last.plan, next).unwrap()
            })
    }

    /// The file once the plan is saved.
    fn save(file: &str, plan: &str) -> String {
        format!("{file}{}", lines_to_save(file, plan).unwrap())
    }

    /// Each channel, with the names of its profiles.
    fn overview(review: &Review) -> Vec<String> {
        let name = |id: &ProfileId| {
            let found = review.profiles.iter().find(|profile| profile.id == *id);
            found.unwrap().name.as_str()
        };
        review
            .channels
            .iter()
            .map(|channel| {
                let mut names: Vec<_> = channel.profiles.iter().map(name).collect();
                names.sort_unstable();
                format!("{}: {}", channel.name, names.join(", "))
            })
            .collect()
    }

    #[test]
    fn reads_the_file_like_freetube() {
        let file = [
            main_profile(&["b", "a"]),
            line("m", "Music", &["a"]),
            line("gone", "Gone", &["a"]),
            "{\"_id\":\"gone\",\"$$deleted\":true}\n".to_owned(),
            "{\"$$indexCreated\":{\"fieldName\":\"name\"}}\n".to_owned(),
            line("m", "Music", &["b"]),
            "{\"_id\":\"m\",\"name\":\"Cut o".to_owned(),
        ]
        .concat();
        let review = review(&file, "").unwrap();
        assert_eq!(overview(&review), ["a: ", "b: Music"]);
        assert_eq!(review.profiles.len(), 1);
    }

    #[test]
    fn refuses_files_it_does_not_understand() {
        assert_eq!(review("", ""), Err(ProfilesError::NoProfiles));
        assert_eq!(review("not json", ""), Err(ProfilesError::NoProfiles));
        // An older version of the profile is readable, but outdated.
        let file =
            main_profile(&[]) + &line("m", "Music", &[]) + "{\"_id\":\"m\",\"channels\":[]}\n";
        assert_eq!(
            review(&file, ""),
            Err(ProfilesError::UnknownFormat { line: 3 })
        );
        assert_eq!(
            review(&main_profile(&[]), "{"),
            Err(ProfilesError::DamagedPlan)
        );
    }

    #[test]
    fn saves_only_what_changed_and_keeps_everything_else() {
        let extra = r##"{"_id":"m","name":"Music","bgColor":"#1","textColor":"#2","new":{"x":1},"subscriptions":[{"id":"a","name":"a","thumbnail":null,"new":2}]}"##;
        let file = format!(
            "{}{}{extra}\n",
            main_profile(&["a", "b"]),
            line("n", "News", &["a"])
        );
        let changed = change_all(&file, [put(&["b"], "m")]);
        let lines = lines_to_save(&file, &changed.plan).unwrap();

        let mut expected: Value = serde_json::from_str(extra).unwrap();
        let added = json!({ "id": "b", "name": "b", "thumbnail": "b.jpg" });
        expected["subscriptions"]
            .as_array_mut()
            .unwrap()
            .push(added);
        let saved: Vec<Value> = lines
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(saved, [expected]);
    }

    #[test]
    fn has_nothing_left_to_do_after_saving() {
        let file = main_profile(&["a", "b"]) + &line("m", "Music", &["a"]);
        let create = Change::Create {
            name: " News ".to_owned(),
        };
        let created = change_all(&file, [create]);
        let news = created
            .profiles
            .iter()
            .find(|profile| profile.is_new)
            .unwrap();
        let changes = [put(&["a", "b"], &news.id.0), take(&["a"], "m")];
        let planned = changes.into_iter().fold(created.clone(), |last, next| {
            change(&file, &last.plan, next).unwrap()
        });

        let saved = review(&save(&file, &planned.plan), &planned.plan).unwrap();
        assert_eq!(overview(&saved), ["a: News", "b: News"]);
        assert_eq!(saved.overridden, Vec::<String>::new());
        assert!(saved.profiles.iter().all(|profile| !profile.is_new));
        assert_eq!(
            lines_to_save(&save(&file, &planned.plan), &saved.plan),
            Ok(String::new())
        );
    }

    #[test]
    fn freetube_wins_for_channels_that_both_changed() {
        let before = main_profile(&["a", "b", "c", "d"])
            + &line("m", "Music", &["a", "b", "c"])
            + &line("n", "News", &[]);
        let moved = [take(&["a", "b", "c"], "m"), put(&["a", "b", "c", "d"], "n")];
        let plan = change_all(&before, moved).plan;

        // Meanwhile in FreeTube: "a" goes to Tech, "b" makes the same move, "d" is unsubscribed.
        let after = main_profile(&["a", "b", "c"])
            + &line("m", "Music", &["a", "c"])
            + &line("n", "News", &["b"])
            + &line("t", "Tech", &["a"]);
        let review = review(&after, &plan).unwrap();
        assert_eq!(overview(&review), ["a: Music, Tech", "b: News", "c: News"]);
        assert_eq!(review.overridden, ["a", "d"]);
        // They are reported once.
        let again = super::review(&after, &review.plan).unwrap();
        assert_eq!(again.overridden, Vec::<String>::new());
        assert_eq!(overview(&again), overview(&review));
    }

    #[test]
    fn does_not_bring_back_profiles_that_freetube_deleted() {
        let before = main_profile(&["a"]) + &line("m", "Music", &[]);
        let plan = change_all(&before, [put(&["a"], "m")]).plan;
        let after = main_profile(&["a"]);
        let review = review(&after, &plan).unwrap();
        assert_eq!(overview(&review), ["a: "]);
        assert_eq!(review.overridden, ["a"]);
        assert_eq!(lines_to_save(&after, &plan), Ok(String::new()));
    }

    #[test]
    fn undoing_a_change_leaves_nothing_to_save() {
        let file = main_profile(&["a", "b"]) + &line("m", "Music", &["a"]);
        let revert = Change::Revert {
            channels: ids(&["b"]),
        };
        let create = Change::Create {
            name: "News".to_owned(),
        };
        for changes in [
            vec![take(&["a"], "m"), put(&["a"], "m")],
            vec![put(&["b"], "m"), revert],
            vec![create, put(&["b"], "m"), Change::Spread, Change::RevertAll],
        ] {
            let review = change_all(&file, changes);
            assert_eq!(lines_to_save(&file, &review.plan), Ok(String::new()));
            assert_eq!(overview(&review), ["a: Music", "b: "]);
        }
    }

    #[test]
    fn keeps_profiles_apart() {
        let file = main_profile(&["a", "b"])
            + &line("m", "Music", &["a", "b"])
            + &line("p", "Podcasts", &["a"])
            + &line("n", "News", &["a"]);
        let group = vec![profile("m"), profile("p")];
        let rule = Change::KeepApart {
            profiles: group.clone(),
        };
        let ruled = change_all(&file, [rule]);
        assert_eq!(ruled.apart, std::slice::from_ref(&group));
        // What already breaks the rule is shown, and stays until someone decides.
        assert_eq!(ruled.channels[0].clashes, group);
        assert_eq!(ruled.channels[1].clashes, []);

        let decided = change(&file, &ruled.plan, put(&["a", "b"], "p")).unwrap();
        assert_eq!(overview(&decided), ["a: News, Podcasts", "b: Podcasts"]);
        assert_eq!(decided.channels[0].clashes, []);

        let forget = Change::AllowTogether { profiles: group };
        let allowed = change(&file, &decided.plan, forget).unwrap();
        assert_eq!(allowed.apart, Vec::<Vec<ProfileId>>::new());
        let both = change(&file, &allowed.plan, put(&["a"], "m")).unwrap();
        assert_eq!(overview(&both), ["a: Music, News, Podcasts", "b: Podcasts"]);
    }

    #[test]
    fn keeps_apart_only_profiles_that_can_be() {
        let file = main_profile(&["a"]) + &line("m", "Music", &["a"]) + &line("p", "Podcasts", &[]);
        let spread = change_all(&file, [Change::Spread]);
        let part = spread
            .profiles
            .iter()
            .find(|one| one.name.starts_with("A–Z"));
        let part = part.unwrap().id.clone();
        let apart = |plan: &str, group: &[ProfileId]| {
            let profiles = group.to_vec();
            change(&file, plan, Change::KeepApart { profiles }).unwrap()
        };

        for other in [profile("m"), profile("gone"), part] {
            let alone = apart(&spread.plan, &[profile("m"), other]);
            assert_eq!(alone.apart, spread.apart);
        }
        let pair = [profile("m"), profile("p")];
        let once = apart(&spread.plan, &pair);
        assert_eq!(once.apart.len(), spread.apart.len() + 1);
        assert_eq!(apart(&once.plan, &pair).apart, once.apart);
    }

    #[test]
    fn spreads_all_channels_alphabetically() {
        let names: Vec<_> = (0..300).map(|number| format!("channel {number}")).collect();
        let mut names: Vec<_> = names.iter().map(String::as_str).collect();
        names.reverse();
        let file = main_profile(&names) + &line("m", "Music", &names);
        let spread = change_all(&file, [Change::Spread]);

        let sizes: Vec<_> = spread
            .profiles
            .iter()
            .map(|profile| (profile.name.as_str(), profile.size))
            .collect();
        assert_eq!(
            sizes,
            [
                ("Music", 300),
                ("A–Z 1", 100),
                ("A–Z 2", 100),
                ("A–Z 3", 100)
            ]
        );
        assert!(spread.channels.iter().all(|channel| channel.is_covered));
        assert_eq!(overview(&spread)[99], "channel 99: A–Z 1, Music");
        assert_eq!(overview(&spread)[100], "channel 100: A–Z 2, Music");
    }

    #[test]
    fn spreads_again_into_the_same_profiles() {
        let file = main_profile(&["a", "b", "c"])
            + &line("1", "A–Z 1", &["a", "c"])
            + &line("2", "A–Z 2", &["a"]);
        let clashing = review(&file, "").unwrap();
        assert_eq!(clashing.channels[0].clashes.len(), 2);

        let spread = change_all(&file, [Change::Spread]);
        assert_eq!(overview(&spread), ["a: A–Z 1", "b: A–Z 1", "c: A–Z 2"]);
        assert_eq!(spread.profiles.len(), 2);
    }

    #[test]
    fn a_profile_that_is_too_large_covers_nothing() {
        let names: Vec<_> = (0..=CHANNEL_LIMIT)
            .map(|number| number.to_string())
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let file = main_profile(&names) + &line("m", "Music", &names);
        let full = review(&file, "").unwrap();
        assert!(full.channels.iter().all(|channel| !channel.is_covered));
        let smaller = change_all(&file, [take(&["0"], "m")]);
        assert_eq!(smaller.profiles[0].size, smaller.limit);
        let covered = smaller.channels.iter().filter(|channel| channel.is_covered);
        assert_eq!(covered.count(), CHANNEL_LIMIT);
    }

    #[test]
    fn rejects_names_that_would_confuse() {
        let file = main_profile(&[]) + &line("m", "Music", &[]);
        for (name, error) in [
            (" ", ProfilesError::EmptyName),
            (" music ", ProfilesError::NameTaken),
        ] {
            let create = Change::Create {
                name: name.to_owned(),
            };
            assert_eq!(change(&file, "", create), Err(error));
        }
    }
}
