import { Effect, Match, Semaphore } from "effect";
import { KeyValueStore } from "effect/persistence";

import {
  Backend,
  type Change,
  type ProfilesError,
  type Review,
  type Subscription,
} from "../platform/backend.ts";
import { FreeTube, type FreeTubeProblem } from "../platform/freetube.ts";
import type { getRuntime } from "../runtime.ts";

const PLAN_KEY = "plan";

type Snapshot = Effect.Success<FreeTube["Service"]["read"]>;
/** A bug, such as a panic in Rust. */
interface Crashed {
  readonly _tag: "Crashed";
}
type Problem = FreeTubeProblem | ProfilesError | Crashed;

type State =
  | { readonly status: "loading" }
  | { readonly status: "failed"; readonly problem: Problem }
  | { readonly status: "ready"; readonly snapshot: Snapshot; readonly review: Review };

export const describe = Match.typeTags<Problem>()({
  OnlyOnDesktop: () =>
    "A browser cannot reach FreeTube's files. Use the desktop app to manage your profiles.",
  NotFound: ({ searched }) =>
    `FreeTube has no profiles on this computer. Start it once, then come back. Looked for ${searched.join(" and ")}.`,
  Running: () => "FreeTube is open, and would undo the changes. Close it, then save again.",
  Outdated: () =>
    "FreeTube has just changed its profiles. Your changes now build on that. Have a look, then save again.",
  Failed: ({ message }) => `FreeTube's file could not be read or written: ${message}`,
  NoProfiles: () => "FreeTube's file has no profiles yet. Start FreeTube once, then come back.",
  UnknownFormat: ({ line }) =>
    `Line ${line} of FreeTube's file has a profile in an unknown format. Nothing was changed.`,
  DamagedPlan: () => "Your unsaved changes are damaged. FreeTube's own profiles are not affected.",
  EmptyName: () => "Please enter a name.",
  NameTaken: () => "There is already a profile with this name.",
  Crashed: () => "Something went wrong. Please try again.",
});

// FreeTube has the profiles. If only the unsaved changes cannot be kept for later, go on without.
const recallPlan = KeyValueStore.KeyValueStore.use((store) => store.get(PLAN_KEY)).pipe(
  Effect.catch((error) => Effect.logWarning(error).pipe(Effect.as(undefined))),
  Effect.map((plan) => plan ?? ""),
);
const rememberPlan = (plan: string) =>
  KeyValueStore.KeyValueStore.use((store) => store.set(PLAN_KEY, plan)).pipe(
    Effect.catch((error) => Effect.logWarning(error)),
  );

export const isChanged = ({ profiles, saved }: Subscription) =>
  profiles.length !== saved.length || profiles.some((profile) => !saved.includes(profile));

/** FreeTube's profiles, and the changes to them that are not saved yet. */
export class Planner {
  readonly #runtime: ReturnType<typeof getRuntime>;
  // Each step builds on the plan of the one before.
  readonly #oneAtATime = Semaphore.makeUnsafe(1);

  current = $state.raw<State>({ status: "loading" });
  /** Why the last change or attempt to save did not work. */
  problem = $state.raw<Problem>();
  /** Channels whose planned change was dropped because FreeTube changed them too. */
  overridden = $state.raw<readonly string[]>([]);

  constructor(runtime: ReturnType<typeof getRuntime>) {
    this.#runtime = runtime;
  }

  /** Reads FreeTube's file again. What changed there wins over what is planned here. */
  refresh = () => this.#run(this.#read());

  /** Plans changes. Returns whether that worked. */
  change = (...changes: readonly Change[]) => {
    this.problem = undefined;
    return this.#run(this.#plan(changes));
  };

  save = () => {
    this.problem = undefined;
    return this.#run(this.#append());
  };

  /** Gives up the unsaved changes and rules when they cannot be read. */
  startOver = () => this.#run(rememberPlan("").pipe(Effect.andThen(this.#read())));

  #run(step: Effect.Effect<void, Problem, Backend | FreeTube | KeyValueStore.KeyValueStore>) {
    return this.#runtime.runPromise(
      step.pipe(
        (effect) => this.#oneAtATime.withPermit(effect),
        // Otherwise, the app would wait forever, or do nothing without saying so.
        Effect.catchDefect((defect) =>
          Effect.logError(defect).pipe(Effect.andThen(Effect.fail<Crashed>({ _tag: "Crashed" }))),
        ),
        Effect.match({
          onSuccess: () => true,
          onFailure: (problem) => {
            if (this.current.status === "ready") {
              this.problem = problem;
            } else {
              this.current = { status: "failed", problem };
            }
            return false;
          },
        }),
      ),
    );
  }

  #show = Effect.fnUntraced({ self: this }, function* (snapshot: Snapshot, review: Review) {
    yield* rememberPlan(review.plan);
    if (review.overridden.length > 0) {
      this.overridden = [...new Set([...this.overridden, ...review.overridden])];
    }
    this.current = { status: "ready", snapshot, review };
  });

  #read = Effect.fn("Planner.read")({ self: this }, function* () {
    const snapshot = yield* (yield* FreeTube).read;
    const plan = this.current.status === "ready" ? this.current.review.plan : yield* recallPlan;
    yield* this.#show(snapshot, yield* (yield* Backend).review(snapshot.text, plan));
    if (this.problem?._tag === "Running" && !snapshot.isRunning) {
      this.problem = undefined;
    }
  });

  #plan = Effect.fn("Planner.plan")({ self: this }, function* (changes: readonly Change[]) {
    const backend = yield* Backend;
    for (const change of changes) {
      if (this.current.status !== "ready") {
        return;
      }
      const { snapshot, review } = this.current;
      yield* this.#show(snapshot, yield* backend.change(snapshot.text, review.plan, change));
    }
  });

  #append = Effect.fn("Planner.append")({ self: this }, function* () {
    if (this.current.status !== "ready") {
      return;
    }
    const { snapshot, review } = this.current;
    const lines = yield* (yield* Backend).linesToSave(snapshot.text, review.plan);
    const freetube = yield* FreeTube;
    // Afterwards, the file says what is left to do: nothing, or what FreeTube changed meanwhile.
    yield* freetube.append(snapshot.text, lines).pipe(
      Effect.tapError(() => this.#read()),
      Effect.andThen(this.#read()),
    );
  });
}
