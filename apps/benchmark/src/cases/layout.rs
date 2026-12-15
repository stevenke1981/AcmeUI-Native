//! Layout cases: `LayoutEngine::compute` on balanced trees of 100, 500 and
//! 1000 nodes at an 800x600 viewport, with a new engine for every call, so each
//! call builds and lays out the whole Taffy tree (the first frame of a view).
//! Tree construction is outside the timing.
//!
//! `layout_frame/*` repeat one frame's layout on the 500-node tree in the four
//! situations of checklist B1 with one engine, which keeps its Taffy tree and
//! the layout of unchanged subtrees between calls (ROADMAP 087):
//!
//! - `noop`: the same tree again.
//! - `paint_only`: an equal tree in separate memory, as a widget tree that only
//!   changed colours converts to. Two equal copies alternate.
//! - `leaf_resize`: one leaf alternates between 10 and 14 px wide.
//! - `keyed_reorder`: the root's children alternate between two orders; every
//!   node keeps its `NodeId`.

use acmeui_core::NodeId;
use acmeui_layout::{LayoutEngine, LayoutNode, LayoutStyle, Length};
use anyhow::Result;

use crate::harness::{CaseResult, MetaValue, RunConfig, check_ok, measure};

const NODE_COUNTS: [usize; 3] = [100, 500, 1000];
const FANOUT: usize = 4;
const VIEWPORT: (f32, f32) = (800.0, 600.0);

const FRAME_NODES: usize = 500;

pub fn run(config: RunConfig) -> Result<Vec<CaseResult>> {
    let mut cases = NODE_COUNTS
        .iter()
        .map(|&count| layout_case(config, count))
        .collect::<Result<Vec<_>>>()?;
    cases.extend(frame_cases(config)?);
    Ok(cases)
}

/// The two trees each B1 situation alternates between.
fn frame_scenarios() -> [(&'static str, LayoutNode, LayoutNode); 4] {
    let base = build_layout_tree(FRAME_NODES);
    let mut resized = base.clone();
    first_leaf(&mut resized).style.width = Length::px(14.0);
    let mut reordered = base.clone();
    reordered.children.rotate_left(1);
    [
        ("noop", base.clone(), base.clone()),
        ("paint_only", base.clone(), base.clone()),
        ("leaf_resize", base.clone(), resized),
        ("keyed_reorder", base, reordered),
    ]
}

fn frame_cases(config: RunConfig) -> Result<Vec<CaseResult>> {
    frame_scenarios()
        .into_iter()
        .map(|(name, first, second)| {
            let mut engine = LayoutEngine::new();
            let results = check_ok(engine.compute(&first, VIEWPORT), "layout")?.len();
            let mut frame = 0usize;
            let samples = if name == "noop" {
                measure(config, || {
                    check_ok(engine.compute(&first, VIEWPORT), "layout")
                })?
            } else {
                measure(config, || {
                    frame += 1;
                    let tree = if frame % 2 == 0 { &first } else { &second };
                    check_ok(engine.compute(tree, VIEWPORT), "layout")
                })?
            };
            CaseResult::from_samples(
                format!("layout_frame/{name}_{FRAME_NODES}_nodes"),
                &samples,
                vec![("layout_results", MetaValue::Count(results as u64))],
            )
        })
        .collect()
}

fn first_leaf(node: &mut LayoutNode) -> &mut LayoutNode {
    if node.children.is_empty() {
        node
    } else {
        first_leaf(&mut node.children[0])
    }
}

fn layout_case(config: RunConfig, count: usize) -> Result<CaseResult> {
    let root = build_layout_tree(count);
    let results = check_ok(LayoutEngine::new().compute(&root, VIEWPORT), "layout")?.len();
    // A new engine per call: nothing is retained, so the whole tree is built.
    let samples = measure(config, || {
        check_ok(LayoutEngine::new().compute(&root, VIEWPORT), "layout")
    })?;
    CaseResult::from_samples(
        format!("layout/{count}_nodes"),
        &samples,
        vec![("layout_results", MetaValue::Count(results as u64))],
    )
}

/// Build a balanced tree with roughly `count` layout nodes.
fn build_layout_tree(count: usize) -> LayoutNode {
    let mut next = 0u64;
    build_subtree(&mut next, count, FANOUT)
}

fn build_subtree(next: &mut u64, count: usize, fanout: usize) -> LayoutNode {
    let id = NodeId::new(*next);
    *next += 1;

    let remaining = count.saturating_sub(1);
    if remaining == 0 {
        return LayoutNode::leaf(
            id,
            LayoutStyle {
                width: Length::px(10.0),
                height: Length::px(10.0),
                ..LayoutStyle::default()
            },
        );
    }

    let n = remaining.min(fanout);
    let base = remaining / n;
    let extra = remaining % n;

    let children: Vec<_> = (0..n)
        .map(|i| {
            let extra_count = usize::from(i < extra);
            build_subtree(next, base + extra_count, fanout)
        })
        .collect();

    LayoutNode::container(id, LayoutStyle::column(), children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_scenarios_change_only_what_they_name() {
        let [noop, paint, resize, reorder] = frame_scenarios();
        assert_eq!(noop.1, noop.2);
        assert_eq!(paint.1, paint.2);

        let mut engine = LayoutEngine::new();
        let before = engine.compute(&resize.1, VIEWPORT).expect("layout");
        let after = engine.compute(&resize.2, VIEWPORT).expect("layout");
        assert_ne!(before, after, "the resized leaf moves its neighbours");

        assert_ne!(reorder.1, reorder.2);
        let ids = |tree: &LayoutNode| {
            let mut ids: Vec<_> = tree.children.iter().map(|child| child.id).collect();
            ids.sort();
            ids
        };
        assert_eq!(ids(&reorder.1), ids(&reorder.2), "same keys, new order");
    }

    #[test]
    fn built_tree_has_the_requested_number_of_nodes() {
        for count in [1, 2, 100, 500, 1000] {
            let root = build_layout_tree(count);
            let mut engine = LayoutEngine::new();
            let snapshot = engine.compute(&root, VIEWPORT).expect("layout");
            assert_eq!(snapshot.len(), count);
        }
    }
}
