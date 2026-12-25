// Asks as the engine answers them (`asks_list`), typed by the generated client: a change to the
// Rust shape stops these from compiling.
import type { AsksAnswer } from "../../../api/generated/input.ts";

export const asks: AsksAnswer = {
  unread: [],
  asks: [
    {
      id: "join:web-1",
      kind: "join",
      title: "web-1 asks to join",
      detail: "Type the code it shows to let it in. It joins as yours.",
      asked_by: null,
      machine: "web-1",
      asked_at: null,
      expires_at: 1_797_000_900,
      page: "/asks",
      answer: "code",
    },
    {
      id: "root_step:rs_1",
      kind: "root_step",
      title: "Claude asks to run as root on dabo",
      detail: "apt-get install -y nginx",
      asked_by: "Claude",
      machine: "dabo",
      asked_at: 1_797_000_000,
      expires_at: 1_797_000_900,
      page: "/machines/root-steps/rs_1",
      answer: "page",
    },
    {
      id: "approval:site:t-9",
      kind: "approval",
      title: "Deploy the site",
      detail: "Push main to the server",
      asked_by: "codex",
      machine: null,
      asked_at: 1_796_999_000,
      expires_at: null,
      page: "/approvals#site-t-9",
      answer: "page",
    },
  ],
};

export const none: AsksAnswer = { asks: [], unread: ["approval"] };
