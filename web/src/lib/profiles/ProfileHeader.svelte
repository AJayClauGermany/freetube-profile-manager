<script lang="ts">
  import type { Profile } from "../platform/backend.ts";

  interface Props {
    readonly profile: Profile;
    readonly limit: number;
    readonly onclick: () => void;
  }

  const { profile, limit, onclick }: Props = $props();

  const { name, color, size, isNew } = $derived(profile);
</script>

<th class="bg-muted sticky top-0 z-10 border-b border-l px-2 py-2 font-medium">
  <button
    type="button"
    class="mx-auto grid min-w-24 gap-0.5 whitespace-nowrap text-center"
    title={`Show what is in ${name}`}
    {onclick}
  >
    <span class="flex items-center justify-center gap-1.5">
      <span class="size-2.5 shrink-0 rounded-full" style:background={color}></span>
      <span class="max-w-32 truncate">{name}</span>
    </span>
    <span
      class={[
        "text-xs tabular-nums",
        size > limit ? "text-destructive font-bold" : "text-muted-foreground font-normal",
      ]}
    >
      {size} / {limit}{#if size > limit}, too many{:else if isNew}, new{/if}
    </span>
  </button>
</th>
