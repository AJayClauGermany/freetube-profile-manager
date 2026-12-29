<script lang="ts">
  import { onMount } from "svelte";

  import { getRuntime } from "../runtime.ts";
  import Failure from "./Failure.svelte";
  import { Planner } from "./planner.svelte.ts";
  import Workspace from "./Workspace.svelte";

  const planner = new Planner(getRuntime());

  onMount(planner.refresh);
</script>

<!-- FreeTube is another window, so whatever changed there happened before this one is used again. -->
<svelte:window onfocus={planner.refresh} />

<main class="flex h-dvh flex-col gap-3 p-4">
  {#if planner.current.status === "loading"}
    <p>Loading…</p>
  {:else if planner.current.status === "failed"}
    <Failure {planner} problem={planner.current.problem} />
  {:else}
    <Workspace
      {planner}
      review={planner.current.review}
      isRunning={planner.current.snapshot.isRunning}
    />
  {/if}
</main>
