import type { Review, Subscription } from "../platform/backend.ts";
import { isChanged } from "./planner.svelte.ts";

interface Filter {
  readonly key: string;
  readonly label: string;
  readonly matches: (channel: Subscription) => boolean;
}

const EVERYTHING: Filter = { key: "all", label: "All channels", matches: () => true };

export const inProfile = (id: string) => `in:${id}`;

/** Ways to narrow down the channels, in groups. */
export const listFilters = ({ profiles, limit }: Review) => {
  const topics = new Set(profiles.filter(({ isSpread }) => !isSpread).map(({ id }) => id));
  return {
    general: [
      EVERYTHING,
      {
        key: "no-topic",
        label: "In no topic yet",
        matches: (channel) => !channel.profiles.some((id) => topics.has(id)),
      },
      {
        key: "uncovered",
        label: `In no profile with at most ${limit}`,
        matches: (channel) => !channel.isCovered,
      },
      {
        key: "clashing",
        label: "In profiles kept apart",
        matches: (channel) => channel.clashes.length > 0,
      },
      { key: "changed", label: "Not saved yet", matches: isChanged },
    ] satisfies Filter[],
    inside: profiles.map(({ id, name }): Filter => ({
      key: inProfile(id),
      label: `In ${name}`,
      matches: (channel) => channel.profiles.includes(id),
    })),
    outside: profiles.map(({ id, name }): Filter => ({
      key: `out:${id}`,
      label: `Not in ${name}`,
      matches: (channel) => !channel.profiles.includes(id),
    })),
  };
};

/** The filter with this key. A profile may be gone since it was chosen. */
export const findFilter = (filters: ReturnType<typeof listFilters>, key: string): Filter =>
  Object.values(filters)
    .flat()
    .find((filter) => filter.key === key) ?? EVERYTHING;
