<script lang="ts">
  import type { listFilters } from "./filters.ts";
  import { field } from "./styles.ts";

  interface Props {
    readonly filters: ReturnType<typeof listFilters>;
    choice: string;
  }

  let { filters, choice = $bindable() }: Props = $props();
</script>

<select bind:value={choice} aria-label="Show" class={[field, "max-w-56"]}>
  {#each filters.general as { key, label } (key)}
    <option value={key}>{label}</option>
  {/each}
  <optgroup label="In a profile">
    {#each filters.inside as { key, label } (key)}
      <option value={key}>{label}</option>
    {/each}
  </optgroup>
  <optgroup label="Not in a profile">
    {#each filters.outside as { key, label } (key)}
      <option value={key}>{label}</option>
    {/each}
  </optgroup>
</select>
