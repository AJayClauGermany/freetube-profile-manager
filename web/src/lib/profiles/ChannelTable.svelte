<!-- One row for each channel, one column for each profile. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";

  import type { Change, Profile, Subscription } from "../platform/backend.ts";
  import ChannelRow from "./ChannelRow.svelte";
  import ProfileHeader from "./ProfileHeader.svelte";

  interface Props {
    readonly channels: readonly Subscription[];
    readonly profiles: readonly Profile[];
    readonly limit: number;
    readonly selected: SvelteSet<string>;
    readonly onchange: (change: Change) => void;
    readonly onprofile: (id: string) => void;
  }

  const { channels, profiles, limit, selected, onchange, onprofile }: Props = $props();

  const selectedHere = $derived(channels.filter(({ id }) => selected.has(id)).length);

  function select(ids: readonly string[], isSelected: boolean) {
    for (const id of ids) {
      if (isSelected) {
        selected.add(id);
      } else {
        selected.delete(id);
      }
    }
  }
</script>

<div class="min-h-0 flex-1 overflow-auto rounded-md border">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th class="bg-muted sticky top-0 left-0 z-20 border-b px-3 py-2 text-left font-medium">
          <label class="flex items-center gap-3">
            <input
              type="checkbox"
              aria-label="Select all shown"
              checked={channels.length > 0 && selectedHere === channels.length}
              indeterminate={selectedHere > 0 && selectedHere < channels.length}
              onchange={({ currentTarget }) =>
                select(
                  channels.map(({ id }) => id),
                  currentTarget.checked,
                )}
            />
            {channels.length}
            {channels.length === 1 ? "channel" : "channels"}
          </label>
        </th>
        {#each profiles as profile (profile.id)}
          <ProfileHeader {profile} {limit} onclick={() => onprofile(profile.id)} />
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each channels as channel (channel.id)}
        <ChannelRow
          {channel}
          {profiles}
          {onchange}
          isSelected={selected.has(channel.id)}
          onselect={(isSelected) => select([channel.id], isSelected)}
        />
      {:else}
        <tr>
          <td colspan={profiles.length + 1} class="text-muted-foreground p-8 text-center">
            No channel matches.
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
