import { describe, expect, it } from "vitest";
import type { KnowledgeEntry } from "./generated/knowledge.ts";
import { Knowledge } from "./knowledge.ts";

const entry = (id: string, kind: KnowledgeEntry["kind"], title: string | null, source: string | null = null): KnowledgeEntry => {
  const [domain = "", topic = ""] = id.split(".");
  return { id, domain, topic, kind, title, text: `${id} text`, refs: [], source, level: "start" };
};

const knowledge = new Knowledge([
  entry("machines.broker.term", "term", "Broker"),
  entry("machines.join.one-line", "drop", "Why one line"),
  entry("machines.ssh.origin", "did_you_know", null, "https://example.org/ssh"),
  entry("agenticff.wip.kanban", "did_you_know", null, "https://example.org/kanban"),
  entry("ops.calls.fact", "did_you_know", null, "https://example.org/ops"),
]);

describe("Knowledge", () => {
  it("finds a term and a drop by id, and only of their kind", () => {
    expect(knowledge.term("machines.broker.term")).toEqual({ word: "Broker", text: "machines.broker.term text" });
    expect(knowledge.term("machines.join.one-line")).toBeUndefined();
    expect(knowledge.drop("machines.join.one-line")?.title).toBe("Why one line");
    expect(knowledge.drop("machines.missing.x")).toBeUndefined();
  });

  it("gives the facts of the domains asked for, in the hub's order", () => {
    expect(knowledge.facts("machines", "agenticff").map((fact) => fact.source)).toEqual([
      "https://example.org/ssh",
      "https://example.org/kanban",
    ]);
    expect(knowledge.facts("identity")).toEqual([]);
  });
});
