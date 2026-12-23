//! Health's arithmetic: the rows of a range made into what Cloud Admin › Service › Health shows
//! (requests per route template, MCP tools, the store, outside providers and the processes, step
//! by step), and the service's objectives over their window. No IO here.

use std::collections::BTreeMap;

use super::super::model::{
    DatabaseHealth, HealthPoint, Kind, LevelPoint, MOST_ROWS, Objective, ObjectiveState,
    OutsideHealth, ProcessHealth, RouteHealth, Row, TableHealth, ToolHealth, Traffic, ms, quantile,
    rfc3339, under,
};
use super::model::{Measures, OBJECTIVES, Select};
use crate::ops::observe::model as names;

/// A histogram added up from rows of the same bounds.
#[derive(Debug, Clone, Default)]
pub struct Hist {
    bounds: Vec<f64>,
    buckets: Vec<u64>,
    pub count: u64,
    pub sum: f64,
}

impl Hist {
    pub fn add(&mut self, row: &Row) {
        self.count += row.count;
        self.sum += row.sum;
        if self.buckets.is_empty() {
            self.bounds.clone_from(&row.bounds);
            self.buckets.clone_from(&row.buckets);
        } else if self.bounds == row.bounds && self.buckets.len() == row.buckets.len() {
            for (mine, theirs) in self.buckets.iter_mut().zip(&row.buckets) {
                *mine += theirs;
            }
        }
    }

    /// The `q` quantile in milliseconds.
    pub fn ms(&self, q: f64) -> Option<f64> {
        ms(quantile(&self.bounds, &self.buckets, q))
    }
}

fn number(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// One route's or one step's requests, added up.
#[derive(Debug, Clone, Default)]
struct Requests {
    all: Hist,
    errors: u64,
    refused: u64,
}

impl Requests {
    fn add(&mut self, row: &Row, status: u16) {
        self.all.add(row);
        if status >= 500 {
            self.errors += row.count;
        } else if status >= 400 {
            self.refused += row.count;
        }
    }

    fn traffic(&self, minutes: f64) -> Traffic {
        Traffic {
            requests: number(self.all.count),
            per_minute: if minutes > 0.0 {
                ((self.all.count as f64 / minutes) * 100.0).round() / 100.0
            } else {
                0.0
            },
            errors: number(self.errors),
            refused: number(self.refused),
            p50_ms: self.all.ms(0.5),
            p95_ms: self.all.ms(0.95),
            p99_ms: self.all.ms(0.99),
        }
    }
}

fn status_of(attributes: &BTreeMap<String, String>) -> u16 {
    attributes
        .get("http.response.status_code")
        .and_then(|status| status.parse().ok())
        .unwrap_or_default()
}

fn attr<'a>(attributes: &'a BTreeMap<String, String>, name: &str, otherwise: &'a str) -> &'a str {
    attributes.get(name).map_or(otherwise, String::as_str)
}

/// The steps of a range: `count` of `step` seconds from `first`.
#[derive(Debug, Clone, Copy)]
pub struct Steps {
    pub first: i64,
    pub step: i64,
    pub count: usize,
}

impl Steps {
    /// The steps covering the `hours` before `now`, each `step` long, the last holding `now`.
    pub fn before(now: i64, hours: u32, step: i64) -> Steps {
        let count = (i64::from(hours) * 3600 / step).max(1);
        let last = now - now.rem_euclid(step);
        Steps {
            first: last - (count - 1) * step,
            step,
            count: usize::try_from(count).unwrap_or(1),
        }
    }

    fn index(&self, at: i64) -> Option<usize> {
        if at < self.first {
            return None;
        }
        usize::try_from((at - self.first) / self.step)
            .ok()
            .filter(|index| *index < self.count)
    }

    pub fn end(&self) -> i64 {
        self.first + self.step * i64::try_from(self.count).unwrap_or(1)
    }

    fn at(&self, index: usize) -> String {
        rfc3339(u64::try_from(self.first + self.step * index as i64).unwrap_or_default())
    }
}

/// What a range's rows come to: everything Health shows but the objectives.
pub fn measures(rows: &[Row], steps: Steps) -> Measures {
    let minutes = (steps.end() - steps.first) as f64 / 60.0;
    let mut all = Requests::default();
    let mut routes: BTreeMap<(String, String), Requests> = BTreeMap::new();
    let mut points = vec![(Requests::default(), 0u64, 0u64); steps.count];
    let mut tools: BTreeMap<(String, String), (Hist, u64)> = BTreeMap::new();
    let mut queries = Hist::default();
    let mut tables: BTreeMap<(String, String), Hist> = BTreeMap::new();
    let mut wait = Hist::default();
    let (mut retried, mut gave_up) = (0u64, 0u64);
    let mut outside: BTreeMap<String, (Hist, u64)> = BTreeMap::new();
    let mut levels: BTreeMap<&str, BTreeMap<i64, f64>> = BTreeMap::new();
    let mut level_steps: BTreeMap<&str, Vec<(f64, u64)>> = BTreeMap::new();
    let mut first = None::<i64>;
    for row in rows {
        let Some(index) = steps.index(row.at) else {
            continue;
        };
        first = Some(first.map_or(row.at, |first: i64| first.min(row.at)));
        let attributes = row.attributes();
        match row.metric.as_str() {
            names::HTTP_SERVER => {
                let status = status_of(&attributes);
                all.add(row, status);
                points[index].0.add(row, status);
                let key = (
                    attr(&attributes, "http.route", "none").to_string(),
                    attr(&attributes, "http.request.method", "_OTHER").to_string(),
                );
                routes.entry(key).or_default().add(row, status);
            }
            names::MCP_TOOL => {
                let failed = attr(&attributes, "outcome", "ok") != "ok";
                let key = (
                    attr(&attributes, "tool", names::OTHER).to_string(),
                    attr(&attributes, "via", "hub").to_string(),
                );
                let tool = tools.entry(key).or_default();
                tool.0.add(row);
                points[index].1 += row.count;
                if failed {
                    tool.1 += row.count;
                    points[index].2 += row.count;
                }
            }
            names::DB_QUERY => {
                queries.add(row);
                let key = (
                    attr(&attributes, "db.collection.name", "none").to_string(),
                    attr(&attributes, "db.operation.name", "OTHER").to_string(),
                );
                tables.entry(key).or_default().add(row);
            }
            names::DB_WAIT => wait.add(row),
            names::DB_RETRIES => match attr(&attributes, "outcome", "") {
                "gave_up" => gave_up += row.value as u64,
                _ => retried += row.value as u64,
            },
            names::HTTP_CLIENT => {
                let host = attr(&attributes, "server.address", names::OTHER).to_string();
                let failed = attributes.contains_key("error.type") || status_of(&attributes) >= 400;
                let entry = outside.entry(host).or_default();
                entry.0.add(row);
                if failed {
                    entry.1 += row.count;
                }
            }
            _ => {}
        }
        if let Some(level) = names::LEVELS.iter().find(|name| **name == row.metric) {
            let key: &str = if *level == names::DB_POOL {
                if attr(&attributes, "db.client.connection.state", "") == "idle" {
                    "pool_idle"
                } else {
                    "pool_used"
                }
            } else {
                level
            };
            if row.kind == Kind::Level {
                *levels.entry(key).or_default().entry(row.at).or_default() += row.value;
                let slot = level_steps
                    .entry(key)
                    .or_insert_with(|| vec![(0.0, 0); steps.count]);
                slot[index].0 += row.sum;
                slot[index].1 = slot[index].1.max(row.count);
            } else {
                // The CPU's time: an increase a minute (or an hour), as a share of a core.
                let slot = level_steps
                    .entry(key)
                    .or_insert_with(|| vec![(0.0, 0); steps.count]);
                slot[index].0 += row.value;
                *levels.entry(key).or_default().entry(row.at).or_default() += row.value;
            }
        }
    }
    let latest = |key: &str| {
        levels
            .get(key)
            .and_then(|by_time| by_time.values().last().copied())
    };
    let cpu_percent = levels.get(names::PROCESS_CPU).and_then(|by_time| {
        let newest = *by_time.keys().last()?;
        let recent: f64 = by_time
            .range(newest - 240..=newest)
            .map(|(_, used)| used)
            .sum();
        let spanned = by_time.range(newest - 240..=newest).count().max(1) as f64 * 60.0;
        Some(((recent / spanned) * 1000.0).round() / 10.0)
    });
    let level_line = |key: &str, cpu: bool| -> Vec<LevelPoint> {
        let slots = level_steps.get(key);
        (0..steps.count)
            .map(|index| LevelPoint {
                at: steps.at(index),
                value: slots.and_then(|slots| {
                    let (sum, count) = slots[index];
                    if cpu {
                        (sum > 0.0).then(|| ((sum / steps.step as f64) * 1000.0).round() / 10.0)
                    } else {
                        (count > 0).then(|| sum / count as f64)
                    }
                }),
            })
            .collect()
    };
    let mut route_rows: Vec<RouteHealth> = routes
        .into_iter()
        .map(|((route, method), requests)| RouteHealth {
            route,
            method,
            traffic: requests.traffic(minutes),
        })
        .collect();
    route_rows.sort_by(|a, b| b.traffic.requests.cmp(&a.traffic.requests));
    route_rows.truncate(MOST_ROWS);
    let mut tool_rows: Vec<ToolHealth> = tools
        .into_iter()
        .map(|((tool, via), (hist, errors))| ToolHealth {
            tool,
            via,
            calls: number(hist.count),
            errors: number(errors),
            p50_ms: hist.ms(0.5),
            p95_ms: hist.ms(0.95),
            p99_ms: hist.ms(0.99),
        })
        .collect();
    tool_rows.sort_by(|a, b| b.calls.cmp(&a.calls));
    tool_rows.truncate(MOST_ROWS);
    let mut table_rows: Vec<TableHealth> = tables
        .into_iter()
        .map(|((table, operation), hist)| TableHealth {
            table,
            operation,
            queries: number(hist.count),
            p95_ms: hist.ms(0.95),
            total_ms: (hist.sum * 10_000.0).round() / 10.0,
        })
        .collect();
    table_rows.sort_by(|a, b| b.total_ms.total_cmp(&a.total_ms));
    table_rows.truncate(MOST_ROWS);
    let mut outside_rows: Vec<OutsideHealth> = outside
        .into_iter()
        .map(|(host, (hist, errors))| OutsideHealth {
            host,
            calls: number(hist.count),
            errors: number(errors),
            p50_ms: hist.ms(0.5),
            p95_ms: hist.ms(0.95),
        })
        .collect();
    outside_rows.sort_by(|a, b| b.calls.cmp(&a.calls));
    outside_rows.truncate(MOST_ROWS);
    Measures {
        since: first.map(|at| rfc3339(u64::try_from(at).unwrap_or_default())),
        requests: all.traffic(minutes),
        timeline: points
            .into_iter()
            .enumerate()
            .map(|(index, (requests, calls, failed))| HealthPoint {
                at: steps.at(index),
                requests: number(requests.all.count),
                errors: number(requests.errors),
                refused: number(requests.refused),
                p50_ms: requests.all.ms(0.5),
                p95_ms: requests.all.ms(0.95),
                tool_calls: number(calls),
                tool_errors: number(failed),
            })
            .collect(),
        routes: route_rows,
        tools: tool_rows,
        database: DatabaseHealth {
            queries: number(queries.count),
            p50_ms: queries.ms(0.5),
            p95_ms: queries.ms(0.95),
            p99_ms: queries.ms(0.99),
            tables: table_rows,
            pool_used: latest("pool_used"),
            pool_idle: latest("pool_idle"),
            wait_p95_ms: wait.ms(0.95),
            retried: number(retried),
            gave_up: number(gave_up),
        },
        outside: outside_rows,
        process: ProcessHealth {
            processes: 0,
            platform: cfg!(target_os = "linux"),
            memory_bytes: latest(names::PROCESS_MEMORY),
            cpu_percent,
            open_files: latest(names::PROCESS_FILES),
            threads: latest(names::PROCESS_THREADS),
            tasks: latest(names::RUNTIME_TASKS),
            memory: level_line(names::PROCESS_MEMORY, false),
            cpu: level_line(names::PROCESS_CPU, true),
        },
    }
}

/// What one objective's rows count: how many were good, of how many.
fn counted(rows: &[Row], select: Select, since: i64) -> (u64, u64) {
    let (mut good, mut total) = (0u64, 0u64);
    for row in rows.iter().filter(|row| row.at >= since) {
        let attributes = row.attributes();
        let Some(threshold) = select.counts(&row.metric, &attributes) else {
            continue;
        };
        total += row.count;
        good += match threshold {
            Some(seconds) => under(&row.bounds, &row.buckets, seconds).unwrap_or_default(),
            None if status_of(&attributes) < 500 => row.count,
            None => 0,
        };
    }
    (good, total)
}

/// Each objective over its window (`window`'s rows, from `since`), its budget's burn over the last
/// hour (from `hour`).
pub fn objectives(window: &[Row], since: i64, hour: i64) -> Vec<Objective> {
    OBJECTIVES
        .iter()
        .map(|objective| {
            let base = Objective {
                id: objective.id.into(),
                name: objective.name.into(),
                good_is: objective.good_is.into(),
                target: objective.target,
                days: objective.days,
                note: objective.note.into(),
                ..Objective::default()
            };
            let Some(select) = objective.select else {
                return Objective {
                    state: ObjectiveState::NotMeasured,
                    ..base
                };
            };
            let (good, total) = counted(window, select, since);
            let (good_hour, total_hour) = counted(window, select, hour);
            let allowed = 1.0 - objective.target;
            let achieved = (total > 0).then(|| good as f64 / total as f64);
            let budget_left =
                achieved.map(|achieved| 1.0 - (1.0 - achieved) / allowed.max(f64::EPSILON));
            let burn_hour = (total_hour > 0).then(|| {
                ((total_hour - good_hour) as f64 / total_hour as f64) / allowed.max(f64::EPSILON)
            });
            let enough = (total as f64) * allowed >= 1.0;
            let state = match budget_left {
                _ if !enough => ObjectiveState::TooFew,
                Some(left) if left > 0.25 => ObjectiveState::Met,
                Some(left) if left > 0.0 => ObjectiveState::AtRisk,
                Some(_) => ObjectiveState::Missed,
                None => ObjectiveState::TooFew,
            };
            let round = |value: f64| (value * 10_000.0).round() / 10_000.0;
            Objective {
                good: number(good),
                total: number(total),
                achieved: achieved.map(round),
                budget_left: budget_left.map(round),
                burn_hour: burn_hour.map(|burn| (burn * 100.0).round() / 100.0),
                state,
                ..base
            }
        })
        .collect()
}
