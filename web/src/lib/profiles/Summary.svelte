<!-- How things stand, and the way to save. -->
<script lang="ts">
  import type { Review } from "../platform/backend.ts";
  import { isChanged, type Planner } from "./planner.svelte.ts";
  import { button, primaryButton } from "./styles.ts";

  interface Props {
    readonly planner: Planner;
    readonly review: Review;
    readonly isRunning: boolean;
    readonly onuncovered: () => void;
  }

  const { planner, review, isRunning, onuncovered }: Props = $props();

  const unsaved = $derived(
    review.channels.filter(isChanged).length + review.profiles.filter(({ isNew }) => isNew).length,
  );
  const uncovered = $derived(review.channels.filter(({ isCovered }) => !isCovered).length);
</script>

<header class="flex flex-wrap items-center gap-x-4 gap-y-2">
  <div class="min-w-0 flex-1 basis-64">
    <h1 class="text-xl font-semibold tracking-tight">FreeTube Profile Manager</h1>
    <p class="text-muted-foreground text-sm">
      {#if uncovered === 0}
        Every channel is in a profile with at most {review.limit} channels.
      {:else}
        <button
          type="button"
          class="hover:text-foreground text-left underline"
          onclick={onuncovered}
        >
          {uncovered} of {review.channels.length} channels are in no profile with at most {review.limit}
        </button>
      {/if}
    </p>
  </div>
  {#if unsaved > 0}
    <p class="text-sm">
      {unsaved}
      {unsaved === 1 ? "change" : "changes"} not saved.
      {#if isRunning}Close FreeTube to save.{/if}
    </p>
    <button type="button" class={button} onclick={() => planner.change({ _tag: "RevertAll" })}>
      Discard
    </button>
    <button type="button" class={primaryButton} onclick={planner.save}>Save to FreeTube</button>
  {/if}
</header>
