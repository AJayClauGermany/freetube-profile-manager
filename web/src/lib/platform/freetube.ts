import { Context, type Effect, Schema } from "effect";

// Generated from the Rust types.
import type { FreeTubeError, Snapshot } from "./tauri/bindings.ts";

/** Browsers cannot reach FreeTube's files. */
export class OnlyOnDesktop extends Schema.TaggedError<
  OnlyOnDesktop,
  { readonly brand: unique symbol }
>()("OnlyOnDesktop", {}) {}

export type FreeTubeProblem = FreeTubeError | OnlyOnDesktop;

/** FreeTube's own file with profiles, on this computer. */
export class FreeTube extends Context.Service<
  FreeTube,
  {
    readonly read: Effect.Effect<Snapshot, FreeTubeProblem>;
    /** Adds lines to the file, unless FreeTube is open or the file no longer says `expected`. */
    readonly append: (expected: string, lines: string) => Effect.Effect<void, FreeTubeProblem>;
  }
>()("web/lib/platform/FreeTube") {}
