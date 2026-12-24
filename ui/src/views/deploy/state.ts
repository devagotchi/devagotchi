// The deploy view's states, and how each step's state is shown: the run is the engine's
// (RunView), and nothing here decides what may happen next: a button shows only for an act the
// engine lists (`acts`, on the run and on each step).

import type { CommandView, RunState, RunView, StepState, StepView } from "../../api/generated/deploy.ts";

/** What the view draws. */
export type DeployState =
  | { kind: "loading" }
  | { kind: "waiting" }
  | { kind: "lost"; message: string }
  | { kind: "ready"; run: RunView; live: boolean };

/** A refusal shown after an act, from the engine's `{code, message, next}`. */
export interface Refused {
  code: string;
  message: string;
  next: string;
}

/** How a step's mark and badge look. */
export type Tone = "neutral" | "success" | "pending" | "warning" | "danger";

export function stepTone(state: StepState): Tone {
  switch (state) {
    case "done":
      return "success";
    case "failed":
      return "danger";
    case "running":
    case "checking":
    case "awaiting_approval":
    case "awaiting_operator":
      return "pending";
    case "next":
    case "waiting":
    case "skipped":
      return "neutral";
  }
}

export function runTone(state: RunState): Tone {
  switch (state) {
    case "running":
      return "pending";
    case "paused":
      return "warning";
    case "failed":
      return "danger";
    case "stopped":
      return "neutral";
    case "finished":
      return "success";
  }
}

/** The step the run is at: the first neither done nor skipped. */
export function current(run: RunView): StepView | undefined {
  return run.steps.find((step) => step.state !== "done" && step.state !== "skipped");
}

/** A step's answers to show: the inputs it asks, as the AI repeated them back. */
export function answersOf(run: RunView, step: StepView): Array<{ id: string; prompt: string; value: string }> {
  if (!step.asks || !step.answered) return [];
  return run.inputs
    .filter((input) => input.value !== undefined && input.value !== null && input.class !== "exposed")
    .map((input) => ({ id: input.id, prompt: input.prompt ?? input.id.replaceAll("_", " "), value: input.value ?? "" }));
}

/** Seconds since `at` (milliseconds), never negative. */
export function secondsSince(at: number, now: number): number {
  return Math.max(0, Math.floor((now - at) / 1000));
}

/** How the driver is heard from: answering, quiet, or gone a while. */
export function heard(run: RunView, now: number): "live" | "silent" | "lapsed" {
  if (run.state === "stopped" || run.state === "finished") return "silent";
  const quiet = secondsSince(run.driver.seen_at, now);
  return quiet < 90 ? "live" : quiet < 15 * 60 ? "silent" : "lapsed";
}

/** A command's output worth opening: something printed. */
export function printed(command: CommandView): boolean {
  return command.output.trim().length > 0;
}

/** The last `lines` lines of `text`: what a running command printed most recently. */
export function tail(text: string, lines: number): string {
  const all = text.replace(/\s+$/, "").split("\n");
  return all.slice(Math.max(0, all.length - lines)).join("\n");
}
