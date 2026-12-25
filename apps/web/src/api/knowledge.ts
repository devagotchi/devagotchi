// The hub's knowledge (`GET /api/v1/knowledge`, `apps/hub/src/ui/knowledge/`), loaded once per
// page and looked up by id: the words a Term explains, a KnowledgeDrop's explainer, a domain's
// DidYouKnow facts (.ai/ui/patterns/knowledge.md). Knowledge is help beside the product, never
// part of a task: when the hub does not answer, a screen shows no help and works as before;
// the refusal is in the buffer `call` keeps, and the next screen asks again.

import { call } from "./call.ts";
import { knowledgeList, type KnowledgeEntry } from "./generated/knowledge.ts";

/** The entries, by id, with the lookups a screen needs. */
export class Knowledge {
  readonly #byId: ReadonlyMap<string, KnowledgeEntry>;
  readonly #all: readonly KnowledgeEntry[];

  constructor(entries: readonly KnowledgeEntry[]) {
    this.#all = entries;
    this.#byId = new Map(entries.map((entry) => [entry.id, entry]));
  }

  /** A `term`: its word and its one-sentence meaning, when the hub has it. */
  term(id: string): { word: string; text: string } | undefined {
    const entry = this.#byId.get(id);
    return entry?.kind === "term" && entry.title ? { word: entry.title, text: entry.text } : undefined;
  }

  /** A `drop`: its heading, explanation and references, when the hub has it. */
  drop(id: string): { title: string; text: string; refs: KnowledgeEntry["refs"] } | undefined {
    const entry = this.#byId.get(id);
    return entry?.kind === "drop" && entry.title ? { title: entry.title, text: entry.text, refs: entry.refs } : undefined;
  }

  /** The `did_you_know` facts of these domains, in the hub's order (by id). */
  facts(...domains: string[]): { text: string; source: string | null }[] {
    return this.#all
      .filter((entry) => entry.kind === "did_you_know" && domains.includes(entry.domain))
      .map((entry) => ({ text: entry.text, source: entry.source }));
  }
}

/** No entries: what a screen has before the answer, or when the hub did not give one. */
export const NO_KNOWLEDGE = new Knowledge([]);

let loading: Promise<Knowledge> | undefined;

/** The hub's knowledge, asked for once and shared by every screen of the page. */
export function loadKnowledge(): Promise<Knowledge> {
  loading ??= call(knowledgeList, undefined).then(
    (answer) => new Knowledge(answer.entries),
    () => {
      loading = undefined;
      return NO_KNOWLEDGE;
    },
  );
  return loading;
}
