//! What a tool call and a tool list cost an AI, as `get_usage_stats` and
//! `get_recent_tool_calls` report it on both surfaces: bytes, time and tokens. Text tokens are
//! an estimate (about four characters a token, [`crate::text_tokens`]; nothing here calls a
//! provider to count them), image tokens are exact ([`crate::visual_tokens`]). Never part of the hub's hashed audit
//! chain: the chain holds what was done, not what it weighed.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// What one call cost, or what several cost together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CallCost {
    /// The answer's bytes as sent.
    pub answer_bytes: u64,
    /// The arguments' bytes as received.
    pub argument_bytes: u64,
    pub duration_ms: u64,
    /// The answer's text in estimated tokens (characters / 4).
    pub text_tokens: u64,
    /// The answer's images in visual tokens (exact).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub visual_tokens: u64,
}

impl CallCost {
    /// Both costs, summed.
    pub fn add(&mut self, other: &CallCost) {
        self.answer_bytes += other.answer_bytes;
        self.argument_bytes += other.argument_bytes;
        self.duration_ms += other.duration_ms;
        self.text_tokens += other.text_tokens;
        self.visual_tokens += other.visual_tokens;
    }
}

/// What a surface's tool list costs before any call: read once per session.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListCost {
    /// Tools in the list.
    pub tools: u64,
    /// The list's bytes, as `tools/list` sends it.
    pub tools_bytes: u64,
    /// The server instructions' bytes.
    pub instructions_bytes: u64,
    /// Both in estimated tokens.
    pub text_tokens: u64,
}

/// Costs summed per tool: how many calls were measured, and what they cost.
#[derive(Debug, Default)]
pub struct CostTally {
    pub(crate) measured: u64,
    pub(crate) total: CallCost,
    pub(crate) tools: BTreeMap<String, (u64, CallCost)>,
}

impl CostTally {
    /// One measured call of `tool`.
    pub fn add(&mut self, tool: &str, cost: &CallCost) {
        self.measured += 1;
        self.total.add(cost);
        let (calls, sum) = self.tools.entry(tool.into()).or_default();
        *calls += 1;
        sum.add(cost);
    }

    /// The calls of `tool` measured, and what they cost; `None` when none were.
    pub fn of(&self, tool: &str) -> Option<(u64, CallCost)> {
        self.tools.get(tool).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_sum_per_tool_and_in_all() {
        let mut tally = CostTally::default();
        let one = CallCost {
            answer_bytes: 100,
            argument_bytes: 10,
            duration_ms: 5,
            text_tokens: 25,
            visual_tokens: 0,
        };
        tally.add("run", &one);
        tally.add("run", &one);
        tally.add(
            "read_image",
            &CallCost {
                visual_tokens: 64,
                ..one
            },
        );
        assert_eq!(tally.measured, 3);
        assert_eq!(tally.total.answer_bytes, 300);
        assert_eq!(tally.total.visual_tokens, 64);
        let (calls, run) = tally.of("run").unwrap();
        assert_eq!((calls, run.text_tokens), (2, 50));
        assert_eq!(tally.of("write_file"), None);
    }
}
