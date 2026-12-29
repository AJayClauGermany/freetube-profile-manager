import { Arbitrary, Effect, Equal, Schema } from "effect";
import { HttpClient, HttpClientResponse } from "effect/http";
import { KeyValueStore } from "effect/persistence";

import { Backend } from "./backend.ts";
import { FreeTube } from "./freetube.ts";
import { Notifications } from "./notifications.ts";
import type { Platform } from "./platform.ts";

class Mismatch extends Schema.TaggedError<Mismatch, { readonly brand: unique symbol }>()(
  "Mismatch",
  {
    actual: Schema.Unknown,
    expected: Schema.Unknown,
  },
) {}

const expectEqual = (actual: unknown, expected: unknown) =>
  Equal.equals(actual, expected) ? Effect.void : Effect.fail(new Mismatch({ actual, expected }));

type Check = Effect.Effect<void, unknown, Platform>;

const plansChanges: Check = Effect.gen(function* () {
  const backend = yield* Backend;
  const file = `${JSON.stringify({
    _id: "allChannels",
    name: "All Channels",
    bgColor: "#000000",
    textColor: "#FFFFFF",
    subscriptions: [{ id: "UC1", name: "Zoë", thumbnail: null }],
  })}\n`;
  // `app-core` tests the logic. This tests the way to it, for all kinds of input and output.
  const { plan, profiles } = yield* backend.change(file, "", { _tag: "Create", name: "Müsic" });
  const [profile] = profiles;
  yield* expectEqual(profile?.name, "Müsic");
  const planned = yield* backend.change(file, plan, {
    _tag: "Put",
    channels: ["UC1"],
    profile: profile?.id ?? "",
  });
  yield* expectEqual(planned.channels[0]?.profiles, [profile?.id]);

  // Half of an emoji, as in `"👋".slice(0, 1)`, is text in JavaScript but not in Rust.
  const cut = yield* backend.change(file, "", { _tag: "Create", name: "a\uD83D" });
  yield* expectEqual(cut.profiles[0]?.name, "a\uFFFD");

  const lines = yield* backend.linesToSave(file, planned.plan);
  const saved = yield* backend.review(file + lines, planned.plan);
  yield* expectEqual(saved.channels[0]?.saved, [profile?.id]);
  yield* expectEqual(yield* Effect.flip(backend.review("", "")), { _tag: "NoProfiles" });
});

const findsFreeTube: Check = FreeTube.use((freetube) => freetube.read).pipe(
  // Most computers that run this do not have it, and say so.
  Effect.catchTags({ NotFound: () => Effect.void, OnlyOnDesktop: () => Effect.void }),
);

const stores: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  yield* store.clear;
  yield* expectEqual(yield* store.get("a"), undefined);
  yield* store.remove("a");

  yield* store.set("a", "1");
  yield* store.set("a", 'ünï\n"quoted"');
  yield* store.set("b", "2");
  yield* expectEqual(yield* store.get("a"), 'ünï\n"quoted"');
  yield* expectEqual((yield* store.keys).toSorted(), ["a", "b"]);

  yield* store.clear;
  yield* expectEqual(yield* store.size, 0);
});

// Half of an emoji, as in `"👋".slice(0, 1)`, is text in JavaScript but not in Rust. Storing it
// crashed the desktop app, while browsers replace it with "�".
const storesAnyText: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  const isStored = Effect.fn("contract.isStored")(function* (text: string) {
    yield* store.set(text, text);
    const stored = yield* store.get(text);
    return stored?.toWellFormed() === text.toWellFormed();
  });
  yield* expectEqual(yield* isStored("a\uD83D"), true);
  const result = yield* Arbitrary.checkEffect(Arbitrary.schema(Schema.String), isStored);
  yield* expectEqual(Arbitrary.formatCheckFailure(result), undefined);
  yield* store.clear;
});

const fetches: Check = Effect.gen(function* () {
  const { name } = yield* HttpClient.get(`${location.origin}/manifest.webmanifest`).pipe(
    Effect.flatMap(HttpClientResponse.schemaBodyJson(Schema.Struct({ name: Schema.String }))),
  );
  yield* expectEqual(name, "FreeTube Profile Manager");
});

const reportsUnreachableServers: Check = HttpClient.get("http://localhost:1").pipe(
  Effect.flip,
  Effect.flatMap((error) => expectEqual(error.reason._tag, "TransportError")),
);

const notifies: Check = Notifications.use((notifications) =>
  notifications.send({ title: "Contract", body: "Notifications work." }),
);

/**
 * The behaviour every platform must share. Runs against the real thing everywhere: in a browser
 * with `pnpm e2e` and in the desktop app with `pnpm e2e:desktop`. Open `/dev/contract` to see it.
 */
export const contract = {
  "plans changes to profiles": plansChanges,
  "reads the profiles of FreeTube, or says why not": findsFreeTube,
  "stores values": stores,
  "stores any text": storesAnyText,
  "fetches over HTTP": fetches,
  "reports unreachable servers": reportsUnreachableServers,
  "sends notifications": notifies,
} satisfies Record<string, Check>;
