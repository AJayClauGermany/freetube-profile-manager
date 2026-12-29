<!-- What to do with all selected channels at once. -->
<script lang="ts">
  import type { SvelteSet } from "svelte/reactivity";

  import type { Change, Profile } from "../platform/backend.ts";
  import type { Planner } from "./planner.svelte.ts";
  import { button, field } from "./styles.ts";

  interface Props {
    readonly planner: Planner;
    readonly profiles: readonly Profile[];
    readonly selected: SvelteSet<string>;
    /** The profile that is shown on its own, to move channels out of it. */
    readonly shown: Profile | undefined;
  }

  const { planner, profiles, selected, shown }: Props = $props();

  let choice = $state("");
  const target = $derived(profiles.find(({ id }) => id === choice) ?? profiles[0]);

  async function apply(...changes: readonly Change[]) {
    if (await planner.change(...changes)) {
      selected.clear();
    }
  }
</script>

{#if target}
  {const channels = $derived([...selected])}
  {const put = $derived({ _tag: "Put", channels, profile: target.id } as const)}
  <div class="bg-muted flex flex-wrap items-center gap-2 rounded-md border px-3 py-2 text-sm">
    <span class="mr-2 font-medium">{selected.size} selected</span>
    <select
      aria-label="Profile for the selected channels"
      class={field}
      value={target.id}
      onchange={({ currentTarget }) => {
        choice = currentTarget.value;
      }}
    >
      {#each profiles as { id, name } (id)}
        <option value={id}>{name}</option>
      {/each}
    </select>
    <button type="button" class={button} onclick={() => apply(put)}>Add</button>
    {#if shown && shown.id !== target.id}
      <button
        type="button"
        class={button}
        onclick={() => apply({ _tag: "Take", channels, profile: shown.id }, put)}
      >
        Move from {shown.name}
      </button>
    {/if}
    <button
      type="button"
      class={button}
      onclick={() => apply({ _tag: "Take", channels, profile: target.id })}
    >
      Remove
    </button>
    <button type="button" class={[button, "ml-auto"]} onclick={() => selected.clear()}>
      Clear selection
    </button>
  </div>
{/if}
