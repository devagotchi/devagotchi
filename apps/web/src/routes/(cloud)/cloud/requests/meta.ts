// Cloud Admin, Requests: what the site's visitors asked the service's staff for on its Talk to an
// expert page (`feedback_requests_list`, `feedback_request_answer`, `feedback_request_close`,
// apps/hub/src/ops/feedback/requests); `requests:read` sees them, `requests:answer` answers and
// closes them.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Requests",
  order: 6,
  icon: "inbox",
  access: "requests:read",
  pages: {
    expert: { label: "Talk to an expert", order: 1 },
  },
} satisfies SectionMeta;
