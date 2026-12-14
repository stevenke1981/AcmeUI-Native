//! Warm-up and timed-sample harness shared by every benchmark case.

use std::hint::black_box;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};

use crate::alloc::AllocCount;
use crate::stats::{Stats, summarize};

/// Warm-up and sample counts for one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunConfig {
    pub warmup: usize,
    pub samples: usize,
}

impl RunConfig {
    /// Default run: enough samples for a stable median on a quiet machine.
    pub const FULL: Self = Self {
        warmup: 10,
        samples: 51,
    };
    /// Smoke run for `--quick`: proves the suite works; its numbers are noisy.
    pub const QUICK: Self = Self {
        warmup: 2,
        samples: 9,
    };
}

/// A fact recorded next to a case's timings, such as a count or checksum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaValue {
    Count(u64),
    Text(String),
}

/// Allocation events and requested bytes per timed call: the smallest and
/// largest values seen across the samples.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllocRange {
    pub events_min: u64,
    pub events_max: u64,
    pub bytes_min: u64,
    pub bytes_max: u64,
}

impl AllocRange {
    fn of(calls: &[AllocCount]) -> Self {
        let events = calls.iter().map(|c| c.events);
        let bytes = calls.iter().map(|c| c.bytes);
        Self {
            events_min: events.clone().min().unwrap_or(0),
            events_max: events.max().unwrap_or(0),
            bytes_min: bytes.clone().min().unwrap_or(0),
            bytes_max: bytes.max().unwrap_or(0),
        }
    }
}

/// Timed samples of one case and the allocations of each timed call.
#[derive(Debug, Clone, PartialEq)]
pub struct Samples {
    pub ns: Vec<u64>,
    pub alloc: AllocRange,
}

/// One finished benchmark case.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseResult {
    pub name: String,
    pub stats: Stats,
    pub alloc: AllocRange,
    pub meta: Vec<(&'static str, MetaValue)>,
}

impl CaseResult {
    /// Build a result from raw samples. Fails when no sample was recorded.
    pub fn from_samples(
        name: impl Into<String>,
        samples: &Samples,
        meta: Vec<(&'static str, MetaValue)>,
    ) -> Result<Self> {
        let name = name.into();
        let stats = summarize(&samples.ns).ok_or_else(|| anyhow!("{name}: no samples recorded"))?;
        Ok(Self {
            name,
            stats,
            alloc: samples.alloc,
            meta,
        })
    }
}

/// Run `op` untimed `warmup` times, then time `samples` runs. Each timed run
/// covers the call and the drop of nothing else: the returned value is dropped
/// after the clock stops. Allocations are counted over the same span, so they
/// cover the call but not the drop. The first error aborts the case.
pub fn measure<T>(config: RunConfig, mut op: impl FnMut() -> Result<T>) -> Result<Samples> {
    for _ in 0..config.warmup {
        black_box(op()?);
    }
    let mut ns = Vec::with_capacity(config.samples);
    let mut calls = Vec::with_capacity(config.samples);
    for _ in 0..config.samples {
        let allocated = AllocCount::now();
        let start = Instant::now();
        let value = op()?;
        let elapsed = start.elapsed();
        calls.push(AllocCount::now().since(allocated));
        ns.push(saturating_nanos(elapsed));
        black_box(value);
    }
    Ok(Samples {
        ns,
        alloc: AllocRange::of(&calls),
    })
}

/// Convert a foreign `Result` (the engines use `Debug` errors) into `anyhow`.
pub fn check_ok<T, E: std::fmt::Debug>(result: Result<T, E>, what: &str) -> Result<T> {
    result.map_err(|error| anyhow!("{what}: {error:?}"))
}

fn saturating_nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_returns_one_sample_per_timed_run() {
        let mut calls = 0usize;
        let config = RunConfig {
            warmup: 3,
            samples: 4,
        };
        let samples = measure(config, || {
            calls += 1;
            Ok(calls)
        })
        .expect("measure");
        assert_eq!(samples.ns.len(), 4);
        assert_eq!(calls, 7, "warm-up runs are untimed but still executed");
    }

    #[test]
    fn measure_records_the_allocations_of_each_call() {
        let config = RunConfig {
            warmup: 1,
            samples: 3,
        };
        let samples = measure(config, || Ok(vec![0u8; 2048])).expect("measure");
        assert!(samples.alloc.events_min >= 1, "{:?}", samples.alloc);
        assert!(samples.alloc.bytes_min >= 2048, "{:?}", samples.alloc);
        assert!(samples.alloc.events_min <= samples.alloc.events_max);
    }

    #[test]
    fn alloc_range_spans_the_calls() {
        let range = AllocRange::of(&[
            AllocCount {
                events: 3,
                bytes: 40,
            },
            AllocCount {
                events: 1,
                bytes: 90,
            },
        ]);
        assert_eq!(
            range,
            AllocRange {
                events_min: 1,
                events_max: 3,
                bytes_min: 40,
                bytes_max: 90
            }
        );
    }

    #[test]
    fn measure_propagates_the_first_error() {
        let config = RunConfig {
            warmup: 0,
            samples: 3,
        };
        let result = measure(config, || Err::<(), _>(anyhow!("boom")));
        assert!(result.is_err());
    }

    #[test]
    fn from_samples_rejects_an_empty_case() {
        let empty = Samples {
            ns: Vec::new(),
            alloc: AllocRange::default(),
        };
        assert!(CaseResult::from_samples("empty", &empty, Vec::new()).is_err());
    }
}
