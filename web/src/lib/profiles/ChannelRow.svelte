<script lang="ts">
  import type { Change, Profile, Subscription } from "../platform/backend.ts";
  import { isChanged } from "./planner.svelte.ts";

  interface Props {
    readonly channel: Subscription;
    readonly profiles: readonly Profile[];
    readonly isSelected: boolean;
    readonly onselect: (isSelected: boolean) => void;
    readonly onchange: (change: Change) => void;
  }

  const { channel, profiles, isSelected, onselect, onchange }: Props = $props();

  function toggle(event: MouseEvent, profile: string) {
    // The box shows what the plan says, once it has changed.
    event.preventDefault();
    const _tag = channel.profiles.includes(profile) ? "Take" : "Put";
    onchange({ _tag, channels: [channel.id], profile });
  }
</script>

<tr class="group">
  <th
    scope="row"
    class="bg-background group-hover:bg-muted sticky left-0 z-10 max-w-80 border-b px-3 py-1.5 text-left font-normal"
  >
    <div class="flex items-center gap-3">
      <label class="flex min-w-0 flex-1 items-center gap-3">
        <input
          type="checkbox"
          aria-label={`Select ${channel.name}`}
          checked={isSelected}
          onchange={({ currentTarget }) => onselect(currentTarget.checked)}
        />
        <span class="truncate" title={channel.name}>{channel.name}</span>
      </label>
      {#if isChanged(channel)}
        <button
          type="button"
          class="text-muted-foreground hover:text-foreground text-xs underline"
          aria-label={`Undo changes to ${channel.name}`}
          onclick={() => onchange({ _tag: "Revert", channels: [channel.id] })}
        >
          Undo
        </button>
      {/if}
    </div>
  </th>
  {#each profiles as { id, name } (id)}
    {const isIn = $derived(channel.profiles.includes(id))}
    {const isClashing = $derived(channel.clashes.includes(id))}
    {const isUnsaved = $derived(isIn !== channel.saved.includes(id))}
    <td
      class={[
        "border-b border-l text-center",
        isClashing ? "bg-destructive/15" : isUnsaved ? "bg-chart-4/25" : "group-hover:bg-muted",
      ]}
      title={isClashing
        ? `${name} is kept apart from another profile that has this channel`
        : isUnsaved
          ? "Not saved yet"
          : undefined}
    >
      <label class="flex h-8 items-center justify-center">
        <input
          type="checkbox"
          aria-label={`${channel.name} in ${name}`}
          checked={isIn}
          onclick={(event) => toggle(event, id)}
        />
      </label>
    </td>
  {/each}
</tr>
