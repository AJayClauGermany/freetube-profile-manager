import { Effect, Layer } from "effect";

import { Backend, toWellFormed } from "../backend.ts";
import { call } from "../command.ts";
import init, { change, linesToSave, review } from "./wasm/app_wasm.js";
import wasm from "./wasm/app_wasm_bg.wasm?url";

/** Runs `app-core` in the browser, as WebAssembly. */
export const WebBackend = Layer.effect(
  Backend,
  Effect.promise(() => init({ module_or_path: wasm })).pipe(
    Effect.as({
      review: (file, plan) => call("review", () => review(file, plan)),
      change: (file, plan, next) => call("change", () => change(file, plan, toWellFormed(next))),
      linesToSave: (file, plan) => call("linesToSave", () => linesToSave(file, plan)),
    }),
  ),
);
