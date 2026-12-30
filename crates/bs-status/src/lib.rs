//! Status context. Invariant: a topic has a current decision only when the latest claim is certain.
use bs_order::Solution;
use serde::{Deserialize, Serialize};

/// Standing of one claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Latest in every optimal order.
    Current,
    /// Followed, in every optimal order, by another claim in the topic.
    Superseded,
    /// Could be latest; the evidence does not decide.
    Contested,
}

/// Project a solution to one status per local claim index.
pub fn project(s: &Solution) -> Vec<Status> {
    let n = s.order.len();
    (0..n)
        .map(|i| {
            if s.certain[i].iter().any(|&later| later) {
                Status::Superseded
            } else if (0..n).all(|j| j == i || s.certain[j][i]) {
                Status::Current
            } else {
                Status::Contested
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn certain_chain_and_tie() {
        assert_eq!(
            project(&bs_order::solve(2, &[(0, 1, 1)])),
            vec![Status::Superseded, Status::Current]
        );
        assert_eq!(
            project(&bs_order::solve(2, &[])),
            vec![Status::Contested, Status::Contested]
        );
        assert_eq!(project(&bs_order::solve(1, &[])), vec![Status::Current]);
    }
}
