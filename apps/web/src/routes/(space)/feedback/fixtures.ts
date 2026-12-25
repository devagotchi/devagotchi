// The drafts the feedback page's stories and tests show, typed against the generated feedback
// types: a change to the Rust shape stops these from compiling. They are shaped as
// `apps/hub/src/ops/feedback/service.rs` writes them.

import { ApiError } from "../../../api/call.ts";
import type { FeedbackDraft } from "../../../api/generated/feedback.ts";

const summary =
  "Hub: main-9e38f47 on linux-aarch64, self-hosted\nMachines: 2 linux-x86_64, 1 windows-aarch64\nMy calls in the last 7 days: read_file 41, run 12 (2 failed), write_pdf 3";

/** The default: a new issue on the project's GitHub. */
export const github: FeedbackDraft = {
  address: "https://github.com/devagotchi/devagotchi/issues/new",
  kind: "github",
  title: "Feedback on Devagotchi",
  summary,
  link: "https://hub.example.com/feedback",
};

/** The owner set an email address on /admin. */
export const email: FeedbackDraft = { ...github, address: "mailto:hub@example.com", kind: "email" };

/** The owner set a web form. */
export const form: FeedbackDraft = { ...github, address: "https://forms.example.com/feedback", kind: "web" };

/** Neither the owner nor the site names an address. */
export const nowhere: FeedbackDraft = { ...github, address: null, kind: "web" };

export const signedOut = new ApiError("sign_in_required", "Sign in to send feedback.", "/auth/login?return_to=%2Ffeedback", 401);

export const unavailable = new ApiError(
  "unavailable",
  "The hub could not read what it keeps just now.",
  "Try again in a moment.",
  503,
);
