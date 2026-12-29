import { Effect, Layer } from "effect";

import { FreeTube, OnlyOnDesktop } from "../freetube.ts";

export const WebFreeTube = Layer.succeed(FreeTube, {
  read: Effect.fail(new OnlyOnDesktop()),
  append: () => Effect.fail(new OnlyOnDesktop()),
});
