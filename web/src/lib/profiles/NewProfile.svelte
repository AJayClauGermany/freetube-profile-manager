<script lang="ts">
  import type { Planner } from "./planner.svelte.ts";
  import { button, field } from "./styles.ts";

  const { planner }: { readonly planner: Planner } = $props();

  let name = $state("");

  async function create(event: SubmitEvent) {
    event.preventDefault();
    if (await planner.change({ _tag: "Create", name })) {
      name = "";
    }
  }
</script>

<form onsubmit={create} class="flex gap-2">
  <input
    bind:value={name}
    aria-label="Name of the new profile"
    placeholder="New profile"
    autocomplete="off"
    class={[field, "w-32"]}
  />
  <button type="submit" class={button}>Add</button>
</form>
