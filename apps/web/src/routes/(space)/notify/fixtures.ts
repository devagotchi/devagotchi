// The hub's answers the notifications page is drawn from in its stories and tests, shaped as
// notify_push_get answers (generated/notify.ts).

import type { PushAnswer } from "../../../api/generated/notify.ts";

export const notifying: PushAnswer = { available: true, public_key: "BKv2c2Vn8n0qkQ", phones: 1 };
export const notifyingTwo: PushAnswer = { available: true, public_key: "BKv2c2Vn8n0qkQ", phones: 2 };
export const firstDevice: PushAnswer = { available: true, public_key: "BKv2c2Vn8n0qkQ", phones: 0 };
export const silentHub: PushAnswer = { available: false, public_key: null, phones: 0 };
