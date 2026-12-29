import { Effect, Layer } from "effect";

import { call } from "../command.ts";
import { FreeTube } from "../freetube.ts";
import { commands } from "./bindings.ts";

export const TauriFreeTube = Layer.succeed(FreeTube, {
  read: call("freetube.read", () => commands.freetubeRead()),
  append: (expected, lines) =>
    call("freetube.append", () => commands.freetubeAppend(expected, lines)).pipe(Effect.asVoid),
});
