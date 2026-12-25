// Settings › Flags' state: reading, refused, or shown with what a change is doing, what it just
// changed, or why it was refused; and a rule in words, as the page and its confirm step say it.
import type { ApiError } from "../../../../../api/call.ts";
import type { Condition, Edition, FlagsAnswer, FlagView, Host, Rule, Value } from "../../../../../api/generated/flags.ts";
import { content as t } from "./content.ts";

export type FlagsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: FlagsAnswer;
      /** The flag a change is being saved for. */
      busy?: string;
      /** The flag just changed. */
      saved?: string;
      /** Why the last change was not made. */
      error?: { key: string; error: ApiError };
    };

/** What a condition is about, as the engine names it. */
export type ConditionKind = "account" | "tenant" | "role" | "plan" | "edition" | "host" | "channel";

export const CONDITION_KINDS: ConditionKind[] = ["role", "plan", "account", "tenant", "edition", "host", "channel"];

/** A condition as the editor holds it: what it is about, and its word. */
export interface ConditionDraft {
  kind: ConditionKind;
  word: string;
}

/** A condition's kind and word. */
export function partsOf(condition: Condition): ConditionDraft {
  const [kind, word] = Object.entries(condition)[0] ?? ["role", ""];
  return { kind: kind as ConditionKind, word: String(word) };
}

/** The condition a draft makes. */
export function conditionOf(draft: ConditionDraft): Condition {
  const word = draft.word.trim();
  switch (draft.kind) {
    case "account":
      return { account: word };
    case "tenant":
      return { tenant: word };
    case "role":
      return { role: word };
    case "plan":
      return { plan: word };
    case "edition":
      return { edition: word as Edition };
    case "host":
      return { host: word as Host };
    case "channel":
      return { channel: word };
  }
}

/** A value in words: on, off, or the word (in plain words where it has some). */
export function valueText(value: Value): string {
  if (typeof value === "boolean") return value ? t.on : t.off;
  return t.words[value] ?? value;
}

/** A condition's word in plain words where it has some (an edition, an address, a channel). */
function wordText({ kind, word }: ConditionDraft): string {
  if (kind === "edition") return t.editions[word] ?? word;
  if (kind === "host") return t.hosts[word] ?? word;
  if (kind === "channel") return t.channels[word] ?? word;
  return word;
}

/** Who a rule is for, in words: everyone, or each condition. */
export function whoText(rule: Rule): string {
  if (rule.when.length === 0) return t.rules.everyone;
  return rule.when
    .map(partsOf)
    .map((part) => `${t.conditions[part.kind] ?? part.kind} ${wordText(part)}`)
    .join(t.rules.and);
}

/** A rule in a line: who, then its value. */
export const ruleText = (rule: Rule) => `${whoText(rule)} ${t.rules.then} ${valueText(rule.value)}`;

/** A flag's rules as numbered lines, for the confirm step's comparison: none, no line. */
export const rulesText = (rules: Rule[]) => rules.map((rule, at) => `${at + 1}. ${ruleText(rule)}`).join("\n");

/** What the editor offers as the flag's value: on and off, or its words. */
export function valuesOf(flag: FlagView): Array<{ value: string; label: string }> {
  if (flag.type === "boolean") {
    return [
      { value: "true", label: t.on },
      { value: "false", label: t.off },
    ];
  }
  return flag.values.map((word) => ({ value: word, label: t.words[word] ?? word }));
}

/** The value a choice in the editor makes, for `flag`. */
export const valueOf = (flag: FlagView, choice: string): Value => (flag.type === "boolean" ? choice === "true" : choice);

/** How many release flags are due soon, and past their last day. */
export function due(answer: FlagsAnswer) {
  const days = answer.flags.map((flag) => flag.last_day?.due);
  return { soon: days.filter((each) => each === "soon").length, past: days.filter((each) => each === "past").length };
}
