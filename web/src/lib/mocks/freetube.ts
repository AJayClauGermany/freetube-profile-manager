import { Effect, Layer } from "effect";

import { FreeTube, type FreeTubeProblem } from "../platform/freetube.ts";

const FIRST =
  `Amber Arctic Bright Copper Coral Daily Digital Electric Éclair Forest Gentle Golden Hidden
  Honest Indigo Iron Jolly Kinetic Lunar Midnight Modern Northern Olive Open Paper Quiet Rapid Rustic
  Silver Simple Solar Tiny Urban Velvet Wandering Wild Yellow Zen 3Blue 80s`.split(/\s+/u);
const SECOND = "Kitchen Labs Records Report Studio Workshop Garage Journal".split(" ");

const channels = FIRST.flatMap((first) => SECOND.map((second) => `${first} ${second}`)).map(
  (name, index) => ({ id: `UC${index}`, name, thumbnail: null }),
);

const profile = (_id: string, name: string, bgColor: string, words: readonly string[]) =>
  `${JSON.stringify({
    _id,
    name,
    bgColor,
    textColor: "#FFFFFF",
    subscriptions: channels.filter((channel) => words.some((word) => channel.name.includes(word))),
  })}\n`;

const SAMPLE = [
  profile("allChannels", "All Channels", "#000000", [""]),
  profile("cooking", "Cooking", "#FF6D00", ["Kitchen"]),
  profile("making", "Making", "#00BFA5", ["Workshop", "Garage", "Labs", "Studio"]),
  profile("music", "Music", "#AA00FF", ["Records", "80s Studio", "Velvet Studio"]),
  profile("news", "News", "#D50000", ["Report", "Journal"]),
].join("");

/** What FreeTube writes when someone puts "Amber Labs" into Music there. */
const CHANGED_BY_FREETUBE = profile("music", "Music", "#AA00FF", ["Records", "Amber Labs"]);

/**
 * FreeTube on a computer, with 320 channels. It keeps what is saved until the page is reloaded.
 * `interferes` changes a profile right before the first attempt to save. `crashes` has a bug that
 * shows the first time that the file is read, and the first time that it is saved.
 */
export const fakeFreeTube = ({ isRunning = false, interferes = false, crashes = false } = {}) =>
  Layer.sync(FreeTube, () => {
    let text = SAMPLE;
    let isChanged = !interferes;
    const bugs = new Set(crashes ? ["read", "append"] : []);
    // Fails like a command that panicked.
    const crashOnce = (name: string) =>
      Effect.suspend(() => (bugs.delete(name) ? Effect.die("a bug") : Effect.void));
    return {
      read: crashOnce("read").pipe(
        Effect.map(() => ({ path: "/home/ada/FreeTube/profiles.db", text, isRunning })),
      ),
      append: Effect.fnUntraced(function* (expected, lines) {
        yield* crashOnce("append");
        yield* Effect.suspend((): Effect.Effect<void, FreeTubeProblem> => {
          if (isRunning) {
            return Effect.fail({ _tag: "Running" });
          }
          if (!isChanged) {
            text += CHANGED_BY_FREETUBE;
            isChanged = true;
          }
          if (text !== expected) {
            return Effect.fail({ _tag: "Outdated" });
          }
          text += lines;
          return Effect.void;
        });
      }),
    };
  });
