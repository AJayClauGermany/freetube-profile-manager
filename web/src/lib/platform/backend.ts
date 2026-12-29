import { Context, type Effect } from "effect";

// Generated from the Rust types.
import type { Change, Profile, ProfilesError, Review, Subscription } from "./web/wasm/app_wasm.js";

export type { Change, Profile, ProfilesError, Review, Subscription };

/** Replaces half an emoji, which Rust rejects. Of all text in a change, only names are typed in. */
export const toWellFormed = (change: Change): Change =>
  change._tag === "Create" ? { ...change, name: change.name.toWellFormed() } : change;

/** Your own application logic: `app-core`, in Rust. Takes the text of FreeTube's file. */
export class Backend extends Context.Service<
  Backend,
  {
    /** Lays the plan, which is empty at first, over what FreeTube has. */
    readonly review: (file: string, plan: string) => Effect.Effect<Review, ProfilesError>;
    /** The same, after adding a change to the plan. */
    readonly change: (
      file: string,
      plan: string,
      change: Change,
    ) => Effect.Effect<Review, ProfilesError>;
    /** What to append to the file to carry out the plan. */
    readonly linesToSave: (file: string, plan: string) => Effect.Effect<string, ProfilesError>;
  }
>()("web/lib/platform/Backend") {}
