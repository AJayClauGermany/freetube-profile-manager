<!-- Rules about profiles that must not share a channel. -->
<script lang="ts">
  import type { Profile, Review } from "../platform/backend.ts";
  import type { Planner } from "./planner.svelte.ts";
  import { button, primaryButton } from "./styles.ts";

  interface Props {
    readonly planner: Planner;
    readonly review: Review;
  }

  const { planner, review }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let chosen = $state<string[]>([]);

  const topics = $derived(review.profiles.filter(({ isSpread }) => !isSpread));
  const nameOf = (id: string) => topics.find((topic: Profile) => topic.id === id)?.name ?? id;

  async function keepApart(event: SubmitEvent) {
    event.preventDefault();
    if (await planner.change({ _tag: "KeepApart", profiles: chosen })) {
      chosen = [];
    }
  }
</script>

<button type="button" class={button} onclick={() => dialog?.showModal()}>
  Keep apart{review.apart.length > 0 ? ` (${review.apart.length})` : ""}…
</button>

<dialog
  bind:this={dialog}
  aria-labelledby="keep-apart"
  class="bg-background text-foreground m-auto w-full max-w-md rounded-lg border p-6 backdrop:bg-black/50"
>
  <h2 id="keep-apart" class="text-lg font-semibold">Keep profiles apart</h2>
  <p class="text-muted-foreground mt-1 text-sm">
    A channel can only be in one of them. Putting it in one takes it out of the others.
  </p>

  {#if review.apart.length > 0}
    <ul class="mt-4 space-y-2 text-sm">
      {#each review.apart as profiles (profiles.join(" "))}
        {const names = $derived(profiles.map(nameOf).join(" or "))}
        <li class="flex items-center justify-between gap-4">
          <span class="min-w-0 wrap-break-word">{names}</span>
          <button
            type="button"
            class={button}
            aria-label={`Allow together: ${names}`}
            onclick={() => planner.change({ _tag: "AllowTogether", profiles })}
          >
            Remove
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <form onsubmit={keepApart} class="mt-4">
    <fieldset class="max-h-64 space-y-1 overflow-auto text-sm">
      <legend class="mb-1 font-medium">Choose at least two</legend>
      {#each topics as { id, name } (id)}
        <label class="flex items-center gap-2">
          <input type="checkbox" bind:group={chosen} value={id} />
          {name}
        </label>
      {/each}
    </fieldset>
    <div class="mt-4 flex justify-end gap-2">
      <button type="button" class={button} onclick={() => dialog?.close()}>Close</button>
      <button type="submit" class={primaryButton} disabled={chosen.length < 2}>
        Keep these apart
      </button>
    </div>
  </form>
</dialog>
