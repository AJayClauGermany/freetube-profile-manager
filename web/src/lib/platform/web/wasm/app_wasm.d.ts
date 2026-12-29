/* tslint:disable */
/* eslint-disable */
/**
 * A `Result`, looking the same as one from a Tauri command.
 */
export type Outcome<T, E> = { status: "ok"; data: T } | { status: "error"; error: E };

/**
 * A channel, and the profiles it is in.
 */
export interface Subscription {
    /**
     * Identifies it.
     */
    id: ChannelId;
    /**
     * Its name.
     */
    name: string;
    /**
     * The profiles it is in, including changes that are not saved. Leaves out "All Channels".
     */
    profiles: ProfileId[];
    /**
     * The profiles it is in according to FreeTube.
     */
    saved: ProfileId[];
    /**
     * Those of `profiles` that are kept apart, but both have it.
     */
    clashes: ProfileId[];
    /**
     * Whether a profile that is not too large has it.
     */
    isCovered: boolean;
}

/**
 * A profile, without its channels. "All Channels" is not one, because it cannot be changed.
 */
export interface Profile {
    /**
     * Identifies it.
     */
    id: ProfileId;
    /**
     * Its name.
     */
    name: string;
    /**
     * Its colour in FreeTube, for CSS.
     */
    color: string;
    /**
     * How many channels it has, including changes that are not saved.
     */
    size: number;
    /**
     * Whether FreeTube does not have it yet.
     */
    isNew: boolean;
    /**
     * Whether it is one of those that all channels are spread over.
     */
    isSpread: boolean;
}

/**
 * FreeTube's profiles with the changes that are not saved yet.
 */
export interface Review {
    /**
     * Pass this to the next call, and keep it. Only this crate knows what it means.
     */
    plan: string;
    /**
     * Every channel, in alphabetical order.
     */
    channels: Subscription[];
    /**
     * Every profile, in alphabetical order. Those that all channels are spread over come last.
     */
    profiles: Profile[];
    /**
     * Which profiles are kept apart, apart from those that all channels are spread over.
     */
    apart: ProfileId[][];
    /**
     * Most channels that a profile should have.
     */
    limit: number;
    /**
     * The names of channels whose planned change was dropped, because FreeTube changed them too.
     */
    overridden: string[];
}

/**
 * Identifies a channel, as on YouTube.
 */
export type ChannelId = string;

/**
 * Identifies a profile in FreeTube.
 */
export type ProfileId = string;

/**
 * Something to change about the profiles. What it names but FreeTube no longer has is ignored.
 */
export type Change = { _tag: "Put"; channels: ChannelId[]; profile: ProfileId } | { _tag: "Take"; channels: ChannelId[]; profile: ProfileId } | { _tag: "Create"; name: string } | { _tag: "Spread" } | { _tag: "KeepApart"; profiles: ProfileId[] } | { _tag: "AllowTogether"; profiles: ProfileId[] } | { _tag: "Revert"; channels: ChannelId[] } | { _tag: "RevertAll" };

/**
 * What `lines_to_save` returns.
 */
export type LinesOutcome = Outcome<string, ProfilesError>;

/**
 * What `review` and `change` return.
 */
export type ReviewOutcome = Outcome<Review, ProfilesError>;

/**
 * Why the profiles could not be read or changed.
 */
export type ProfilesError = { _tag: "NoProfiles" } | { _tag: "UnknownFormat"; line: number } | { _tag: "DamagedPlan" } | { _tag: "EmptyName" } | { _tag: "NameTaken" };


/**
 * See `app_core::change`.
 */
export function change(file: string, plan: string, change: Change): ReviewOutcome;

/**
 * See `app_core::lines_to_save`.
 */
export function linesToSave(file: string, plan: string): LinesOutcome;

/**
 * See `app_core::review`.
 */
export function review(file: string, plan: string): ReviewOutcome;

/**
 * Runs once, when the module loads. Panics and logs go to the browser's console.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly change: (a: number, b: number, c: number, d: number, e: any) => [number, number, number];
    readonly linesToSave: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly review: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly start: () => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
