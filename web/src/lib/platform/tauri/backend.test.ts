import { expect, it } from "@effect/vitest";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { Cause, Effect, Exit } from "effect";
import { afterEach } from "vite-plus/test";

import { Backend } from "../backend.ts";
import { TauriBackend } from "./backend.ts";

const lines = Backend.use((backend) => backend.linesToSave("file", "plan")).pipe(
  Effect.provide(TauriBackend),
);

afterEach(clearMocks);

it.effect("calls the Rust command", () =>
  Effect.gen(function* () {
    mockIPC((command, args) => `${command} ${JSON.stringify(args)}`);
    expect(yield* lines).toBe('lines_to_save {"file":"file","plan":"plan"}');
  }),
);

it.effect("exposes errors from the command", () =>
  Effect.gen(function* () {
    mockIPC(() => Promise.reject({ _tag: "NoProfiles" }));
    expect(yield* Effect.flip(lines)).toEqual({ _tag: "NoProfiles" });
  }),
);

it.effect("treats IPC failures as defects", () =>
  Effect.gen(function* () {
    mockIPC(() => Promise.reject("Command lines_to_save not found"));
    const exit = yield* Effect.exit(lines);
    expect(Exit.isFailure(exit) && Cause.hasDies(exit.cause)).toBe(true);
  }),
);
