<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";

  import type { Review } from "../platform/backend.ts";
  import ChannelTable from "./ChannelTable.svelte";
  import FilterChoice from "./FilterChoice.svelte";
  import { findFilter, inProfile, listFilters } from "./filters.ts";
  import KeepApart from "./KeepApart.svelte";
  import NewProfile from "./NewProfile.svelte";
  import Notice from "./Notice.svelte";
  import { describe, type Planner } from "./planner.svelte.ts";
  import Selection from "./Selection.svelte";
  import { button, field } from "./styles.ts";
  import Summary from "./Summary.svelte";

  interface Props {
    readonly planner: Planner;
    readonly review: Review;
    readonly isRunning: boolean;
  }

  const { planner, review, isRunning }: Props = $props();

  /** How many names of channels to list before it gets too long to read. */
  const MANY = 10;

  const selected = new SvelteSet<string>();
  let query = $state("");
  let filterKey = $state("all");

  const filters = $derived(listFilters(review));
  const shownChannels = $derived.by(() => {
    const { matches } = findFilter(filters, filterKey);
    const text = query.trim().toLowerCase();
    return review.channels.filter(
      (channel) => matches(channel) && channel.name.toLowerCase().includes(text),
    );
  });
  const overridden = $derived.by(() => {
    const names = planner.overridden.slice(0, MANY).join(", ");
    const more = planner.overridden.length - MANY;
    return more > 0 ? `${names} and ${more} more` : names;
  });
</script>

<Summary
  {planner}
  {review}
  {isRunning}
  onuncovered={() => {
    filterKey = "uncovered";
  }}
/>

{#if planner.problem}
  <Notice
    role="alert"
    action="Close"
    onaction={() => {
      planner.problem = undefined;
    }}
  >
    {describe(planner.problem)}
  </Notice>
{/if}
{#if planner.overridden.length > 0}
  <Notice
    action="Close"
    onaction={() => {
      planner.overridden = [];
    }}
  >
    FreeTube changed these channels too, so it keeps its version: {overridden}
  </Notice>
{/if}

<div class="flex flex-wrap items-center gap-2">
  <input
    type="search"
    bind:value={query}
    aria-label="Search channels"
    placeholder="Search channels"
    class={[field, "flex-1 basis-40"]}
  />
  <FilterChoice {filters} bind:choice={filterKey} />
  <NewProfile {planner} />
  <button
    type="button"
    class={button}
    title={`Spreads all channels alphabetically over profiles with at most ${review.limit}`}
    onclick={() => planner.change({ _tag: "Spread" })}
  >
    {review.profiles.some(({ isSpread }) => isSpread) ? "Update" : "Make"} A–Z profiles
  </button>
  <KeepApart {planner} {review} />
</div>

{#if selected.size > 0}
  <Selection
    {planner}
    {selected}
    profiles={review.profiles}
    shown={review.profiles.find(({ id }) => inProfile(id) === filterKey)}
  />
{/if}

<ChannelTable
  channels={shownChannels}
  profiles={review.profiles}
  limit={review.limit}
  {selected}
  onchange={planner.change}
  onprofile={(id) => {
    filterKey = filterKey === inProfile(id) ? "all" : inProfile(id);
  }}
/>
