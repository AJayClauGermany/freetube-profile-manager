import { Layer } from "effect";

import { Backend } from "../backend.ts";
import { call } from "../command.ts";
import { commands } from "./bindings.ts";

/** Calls the Rust commands. Does not compile if `Backend` and the generated bindings disagree. */
export const TauriBackend = Layer.succeed(Backend, {
  review: (file, plan) => call("review", () => commands.review(file, plan)),
  change: (file, plan, change) => call("change", () => commands.change(file, plan, change)),
  linesToSave: (file, plan) => call("linesToSave", () => commands.linesToSave(file, plan)),
});
