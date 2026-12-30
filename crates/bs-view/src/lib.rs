//! Presentation model context: all geometry of the stitch map is decided here; the browser only draws.
use bs_engine::Analysis;
use bs_evidence::Reason;
use serde::{Deserialize, Serialize};

/// Horizontal distance between positions.
pub const STEP_X: u32 = 240;
/// Vertical distance between lanes.
pub const STEP_Y: u32 = 120;

/// A placed decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    /// Index into the analysis decisions.
    pub decision: usize,
    /// Left.
    pub x: u32,
    /// Top.
    pub y: u32,
}

/// A stitch between two nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stitch {
    /// Start decision.
    pub from: usize,
    /// End decision.
    pub to: usize,
    /// False draws a loose, dashed stitch.
    pub certain: bool,
    /// Strongest evidence for this direction.
    pub reason: Option<Reason>,
}

/// The drawable map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Map {
    /// Lane labels top to bottom.
    pub lanes: Vec<String>,
    /// Nodes.
    pub nodes: Vec<Node>,
    /// Stitches along each lane.
    pub stitches: Vec<Stitch>,
    /// Canvas width.
    pub width: u32,
    /// Canvas height.
    pub height: u32,
}

/// Lay out one lane per topic.
pub fn layout(a: &Analysis) -> Map {
    let mut lanes: Vec<String> = Vec::new();
    let mut nodes = Vec::new();
    let mut stitches = Vec::new();
    let mut widest = 0;
    for (i, d) in a.decisions.iter().enumerate() {
        if lanes.last() != Some(&d.topic) {
            lanes.push(d.topic.clone());
        }
        let lane = u32::try_from(lanes.len() - 1).unwrap_or(0);
        let pos = u32::try_from(d.position).unwrap_or(0);
        widest = widest.max(pos + 1);
        nodes.push(Node { decision: i, x: pos * STEP_X + 16, y: lane * STEP_Y + 36 });
        if d.position > 0 {
            let reason = a.constraints.iter().filter(|c| c.before == i - 1 && c.after == i).map(|c| c.reason).max();
            stitches.push(Stitch { from: i - 1, to: i, certain: d.certain, reason });
        }
    }
    let height = u32::try_from(lanes.len()).unwrap_or(0) * STEP_Y + 24;
    Map { lanes, nodes, stitches, width: widest * STEP_X + 16, height }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_source::{Kind, Source};
    #[test]
    fn lanes_and_stitches_follow_order() {
        let s = vec![Source { name: "c".into(), kind: Kind::Chat, content: "[db] decided sqlite\n[db] switch to postgres instead of sqlite\n[ui] decided dark mode".into() }];
        let m = layout(&bs_engine::analyze(&s, &[]).unwrap());
        assert_eq!(m.lanes, vec!["db", "ui"]);
        assert_eq!(m.stitches.len(), 1);
        assert!(m.stitches[0].certain);
        assert!(m.nodes[1].x > m.nodes[0].x);
    }
}
