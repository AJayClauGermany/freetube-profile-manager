<!-- Something to know about, with a way to act on it or to close it. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { button } from "./styles.ts";

  interface Props {
    readonly role?: "alert" | "status";
    readonly action: string;
    readonly onaction: () => void;
    readonly children: Snippet;
  }

  const { role = "status", action, onaction, children }: Props = $props();
</script>

<div
  {role}
  class={[
    "flex items-center justify-between gap-4 rounded-md border px-3 py-2 text-sm",
    role === "alert" ? "border-destructive/50 text-destructive" : "bg-muted",
  ]}
>
  <p class="min-w-0 wrap-break-word">{@render children()}</p>
  <button type="button" class={button} onclick={onaction}>{action}</button>
</div>
