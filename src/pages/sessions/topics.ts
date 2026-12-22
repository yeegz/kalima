import type { Chapter } from "@/bindings";

export type Topic = { title: string; at_ms: number };

/** The chapters that say when they start, in the order they were talked about. */
export const topicsOf = (chapters: Chapter[] | undefined): Topic[] =>
  (chapters ?? [])
    .filter((c): c is Topic => c.at_ms != null)
    .sort((a, b) => a.at_ms - b.at_ms);

/** Which topic a moment belongs to, a little early counting as in it. */
export const topicAt = (topics: Topic[], ms: number): number => {
  let at = 0;
  topics.forEach((topic, i) => {
    if (topic.at_ms <= ms + 500) at = i;
  });
  return at;
};
