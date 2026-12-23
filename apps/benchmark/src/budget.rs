//! Allocation budgets: the regression gate for `--check-budgets`.
//!
//! Timings are not gated. CI runners differ from run to run, so a time limit
//! would either fail at random or be too loose to catch anything. Allocation
//! counts per call are the same on every sample and on every machine for the
//! cases below (Windows and Linux CI agree exactly), so they can be checked.
//!
//! Each gated case has a baseline: allocations and bytes per call, measured in
//! a release build. A run fails when a case allocates more than its baseline
//! plus `TOLERANCE_PERCENT`; a zero baseline allows no allocation at all.
//! A change that legitimately allocates more updates the baseline in the same
//! pull request, so the reviewer sees the new cost.

use crate::harness::CaseResult;

/// Headroom over the baseline before a case fails.
pub const TOLERANCE_PERCENT: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Budget {
    /// Allocation events and bytes per call, measured in a release build.
    Baseline { events: u64, bytes: u64 },
    /// Not gated, with the reason.
    NotGated(&'static str),
}

const HOST_FONTS: Budget =
    Budget::NotGated("shapes with the host's system fonts, so allocations differ between machines");

const fn baseline(events: u64, bytes: u64) -> Budget {
    Budget::Baseline { events, bytes }
}

/// One entry per case in the suite; a case without an entry fails the check.
/// Baselines: ROADMAP 084 release runs, identical on Windows x86_64 and Linux CI;
/// lowered by the shape cache (ROADMAP 086) and the retained layout tree (087).
pub const BUDGETS: &[(&str, Budget)] = &[
    // ROADMAP 087: a new engine per call builds the whole tree (first frame).
    ("layout/100_nodes", baseline(535, 557_176)),
    ("layout/500_nodes", baseline(3_670, 3_108_616)),
    ("layout/1000_nodes", baseline(5_131, 5_305_216)),
    // ROADMAP 087: the engine retains its Taffy tree; each was 4,149 / 2.96 MB.
    ("layout_frame/noop_500_nodes", baseline(1, 25_616)),
    ("layout_frame/paint_only_500_nodes", baseline(1, 25_616)),
    (
        "layout_frame/leaf_resize_500_nodes",
        baseline(2_289, 1_078_096),
    ),
    ("layout_frame/keyed_reorder_500_nodes", baseline(3, 26_536)),
    // Bytes vary between 131,612 and 158,508 per call; the maximum is used.
    (
        "reconcile/100_keys_5_rounds_fresh_tree",
        baseline(773, 158_508),
    ),
    (
        "retained/widget_to_views_1011_widgets",
        baseline(1_023, 78_828),
    ),
    (
        "retained/reconcile_steady_1011_widgets",
        baseline(1_359, 253_432),
    ),
    ("retained/bind_1011_widgets", baseline(21, 77_804)),
    (
        "retained/to_layout_with_binding_1011_widgets",
        baseline(1_011, 196_820),
    ),
    (
        "frame_build/1200_quads_100_clipped_50_text",
        baseline(3, 79_600),
    ),
    ("widget_tree/build_50_rows", baseline(356, 167_828)),
    ("text/shape_prepare_4_strings", HOST_FONTS),
    ("text/atlas_pressure_multipage", HOST_FONTS),
    // ROADMAP 086 shape cache (was 100,680 allocations, 33.8 MB), then 087.
    ("text/layout_50_labels", baseline(607, 1_007_896)),
    // ROADMAP 086 shape cache (was 125,831 allocations, 42.2 MB), then 087.
    ("text/layout_then_paint_50_labels", baseline(758, 1_259_126)),
    ("render_cpu/2000_quads_scale_1.0", baseline(0, 0)),
    ("render_cpu/2000_quads_scale_2.0", baseline(0, 0)),
    // ROADMAP 084: pooled layer buffers; a steady layer frame allocates nothing.
    ("render_cpu/layer_small_40x40", baseline(0, 0)),
    ("render_cpu/layer_full_frame", baseline(0, 0)),
    ("render_cpu/layer_nested_3_small_40x40", baseline(0, 0)),
    // ROADMAP 235: comparing with the previous frame allocates nothing.
    ("render_cpu/2000_quads_unchanged", baseline(0, 0)),
    ("render_cpu/2000_quads_one_quad_changed", baseline(0, 0)),
];

/// Largest value allowed for a baseline: `baseline + TOLERANCE_PERCENT`, rounded up.
pub fn limit(baseline: u64) -> u64 {
    baseline + (baseline * TOLERANCE_PERCENT).div_ceil(100)
}

/// The result of checking one case, or a budget without a case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Within {
        name: String,
        events: u64,
        bytes: u64,
        budget: (u64, u64),
    },
    Over {
        name: String,
        events: u64,
        bytes: u64,
        budget: (u64, u64),
    },
    NotGated {
        name: String,
        reason: &'static str,
    },
    /// The suite ran a case that has no budget entry.
    Unbudgeted {
        name: String,
    },
    /// A budget entry names a case the suite did not run.
    Stale {
        name: &'static str,
    },
}

impl Outcome {
    pub fn failed(&self) -> bool {
        matches!(
            self,
            Self::Over { .. } | Self::Unbudgeted { .. } | Self::Stale { .. }
        )
    }
}

/// Check every case against `budgets`. The order follows the suite, then any
/// stale budgets.
pub fn check(cases: &[CaseResult], budgets: &[(&'static str, Budget)]) -> Vec<Outcome> {
    let mut outcomes: Vec<Outcome> = cases
        .iter()
        .map(|case| {
            let name = case.name.clone();
            let (events, bytes) = (case.alloc.events_max, case.alloc.bytes_max);
            match budgets.iter().find(|(budgeted, _)| *budgeted == case.name) {
                None => Outcome::Unbudgeted { name },
                Some((_, Budget::NotGated(reason))) => Outcome::NotGated { name, reason },
                Some((
                    _,
                    Budget::Baseline {
                        events: e,
                        bytes: b,
                    },
                )) => {
                    let budget = (limit(*e), limit(*b));
                    if events <= budget.0 && bytes <= budget.1 {
                        Outcome::Within {
                            name,
                            events,
                            bytes,
                            budget,
                        }
                    } else {
                        Outcome::Over {
                            name,
                            events,
                            bytes,
                            budget,
                        }
                    }
                }
            }
        })
        .collect();
    outcomes.extend(
        budgets
            .iter()
            .filter(|(name, _)| !cases.iter().any(|case| case.name == *name))
            .map(|(name, _)| Outcome::Stale { name }),
    );
    outcomes
}

/// Print one line per outcome and return the number of failures.
pub fn print(outcomes: &[Outcome]) -> usize {
    println!();
    println!(
        "allocation budgets (baseline + {TOLERANCE_PERCENT}%, worst call of the run; timings are not gated)"
    );
    for outcome in outcomes {
        match outcome {
            Outcome::Within {
                name,
                events,
                bytes,
                budget,
            } => println!(
                "  ok    {name:<54} {events:>8} / {:<8} allocs {bytes:>10} / {} B",
                budget.0, budget.1
            ),
            Outcome::Over {
                name,
                events,
                bytes,
                budget,
            } => println!(
                "  OVER  {name:<54} {events:>8} / {:<8} allocs {bytes:>10} / {} B",
                budget.0, budget.1
            ),
            Outcome::NotGated { name, reason } => println!("  skip  {name:<54} {reason}"),
            Outcome::Unbudgeted { name } => {
                println!("  NEW   {name:<54} no budget: add it to apps/benchmark/src/budget.rs")
            }
            Outcome::Stale { name } => {
                println!("  STALE {name:<54} budget names a case the suite did not run")
            }
        }
    }
    let failures = outcomes.iter().filter(|o| o.failed()).count();
    if failures == 0 {
        println!("allocation budgets: PASS");
    } else {
        println!("allocation budgets: FAIL ({failures})");
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::{AllocRange, CaseResult};
    use crate::stats::summarize;

    fn case(name: &str, events: u64, bytes: u64) -> CaseResult {
        CaseResult {
            name: name.into(),
            stats: summarize(&[1]).expect("one sample"),
            alloc: AllocRange {
                events_min: events,
                events_max: events,
                bytes_min: bytes,
                bytes_max: bytes,
            },
            meta: Vec::new(),
        }
    }

    #[test]
    fn limit_adds_ten_percent_rounded_up_and_keeps_zero_strict() {
        assert_eq!(limit(0), 0);
        assert_eq!(limit(1), 2);
        assert_eq!(limit(100), 110);
        assert_eq!(limit(4_149), 4_564);
    }

    #[test]
    fn cases_within_at_and_over_the_limit() {
        let budgets = [("a", baseline(100, 1_000)), ("z", baseline(0, 0))];
        let at = check(&[case("a", 110, 1_100), case("z", 0, 0)], &budgets);
        assert!(at.iter().all(|o| !o.failed()), "{at:?}");
        let events_over = check(&[case("a", 111, 1_000), case("z", 0, 0)], &budgets);
        assert!(events_over[0].failed());
        let bytes_over = check(&[case("a", 100, 1_101), case("z", 0, 0)], &budgets);
        assert!(bytes_over[0].failed());
        let zero_broken = check(&[case("a", 100, 1_000), case("z", 1, 8)], &budgets);
        assert!(!zero_broken[0].failed() && zero_broken[1].failed());
    }

    #[test]
    fn the_worst_call_is_checked_not_the_best() {
        let mut noisy = case("a", 100, 1_000);
        noisy.alloc.events_max = 200;
        assert!(check(&[noisy], &[("a", baseline(100, 1_000))])[0].failed());
    }

    #[test]
    fn missing_and_stale_budgets_fail_and_not_gated_passes() {
        let budgets = [("gone", baseline(1, 1)), ("fonts", HOST_FONTS)];
        let outcomes = check(&[case("new", 0, 0), case("fonts", 9_999, 9_999)], &budgets);
        assert_eq!(
            outcomes,
            vec![
                Outcome::Unbudgeted { name: "new".into() },
                Outcome::NotGated {
                    name: "fonts".into(),
                    reason: match HOST_FONTS {
                        Budget::NotGated(reason) => reason,
                        Budget::Baseline { .. } => unreachable!(),
                    },
                },
                Outcome::Stale { name: "gone" },
            ]
        );
        assert_eq!(outcomes.iter().filter(|o| o.failed()).count(), 2);
    }

    #[test]
    fn budget_names_are_unique() {
        for (index, (name, _)) in BUDGETS.iter().enumerate() {
            assert!(
                BUDGETS[index + 1..].iter().all(|(other, _)| other != name),
                "duplicate budget for {name}"
            );
        }
    }
}
