<!-- Shown instead of the profiles when they cannot be read. -->
<script lang="ts">
  import { describe, type Planner } from "./planner.svelte.ts";
  import { button } from "./styles.ts";

  interface Props {
    readonly planner: Planner;
    readonly problem: Parameters<typeof describe>[0];
  }

  const { planner, problem }: Props = $props();
</script>

<h1 class="text-xl font-semibold tracking-tight">FreeTube Profile Manager</h1>
<p role="alert" class="max-w-prose wrap-break-word">{describe(problem)}</p>
{#if problem._tag === "DamagedPlan"}
  <button type="button" class={[button, "self-start"]} onclick={planner.startOver}>
    Give up the unsaved changes
  </button>
{:else if problem._tag !== "OnlyOnDesktop"}
  <button type="button" class={[button, "self-start"]} onclick={planner.refresh}>
    Try again
  </button>
{/if}
