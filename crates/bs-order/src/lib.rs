//! Ordering context. Finds the order violating the least evidence weight (weighted feedback arc
//! set, exact subset dynamic programme) and reports which pairs hold in *every* optimal order.
//! Time O(n^2 * 2^n * n), memory O(2^n) for n <= `EXACT_LIMIT`.

/// Largest topic solved exactly.
pub const EXACT_LIMIT: usize = 12;

/// Result for one topic. Indices are local to the problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    /// Chosen order, earliest first.
    pub order: Vec<usize>,
    /// Violated evidence weight.
    pub cost: u64,
    /// `certain[a][b]`: a precedes b in all optimal orders.
    pub certain: Vec<Vec<bool>>,
    /// False when the topic was too large and only input order is offered.
    pub exact: bool,
}

/// Minimum cost, optionally forcing `first` to precede `second`.
fn solve_dp(n: usize, w: &[Vec<u64>], force: Option<(usize, usize)>) -> (u64, Vec<usize>) {
    let full = (1usize << n) - 1;
    let mut best = vec![u64::MAX; full + 1];
    let mut last = vec![usize::MAX; full + 1];
    best[0] = 0;
    for mask in 0..=full {
        if best[mask] == u64::MAX {
            continue;
        }
        // Descending so ties resolve to input order in the reconstructed result.
        for v in (0..n).rev() {
            if mask & (1 << v) != 0 || force.is_some_and(|(f, s)| v == s && mask & (1 << f) == 0) {
                continue;
            }
            // Placing v now breaks "v before u" for every u already placed.
            let add: u64 = (0..n)
                .filter(|u| mask & (1 << u) != 0)
                .map(|u| w[v][u])
                .sum();
            let next = mask | (1 << v);
            let cost = best[mask].saturating_add(add);
            if cost < best[next] || (cost == best[next] && v > last[next]) {
                best[next] = cost;
                last[next] = v;
            }
        }
    }
    let mut order = Vec::with_capacity(n);
    let mut mask = full;
    while mask != 0 {
        let v = last[mask];
        order.push(v);
        mask &= !(1 << v);
    }
    order.reverse();
    (best[full], order)
}

/// Solve a topic. `edges` are `(before, after, weight)`; out-of-range or self edges are ignored.
pub fn solve(n: usize, edges: &[(usize, usize, u32)]) -> Solution {
    if n == 0 || n > EXACT_LIMIT {
        return Solution {
            order: (0..n).collect(),
            cost: 0,
            certain: vec![vec![false; n]; n],
            exact: n == 0,
        };
    }
    let mut w = vec![vec![0u64; n]; n];
    for &(a, b, x) in edges {
        if a < n && b < n && a != b {
            w[a][b] += u64::from(x);
        }
    }
    let (cost, order) = solve_dp(n, &w, None);
    let mut certain = vec![vec![false; n]; n];
    for i in 0..n {
        for j in i + 1..n {
            let (a, b) = (order[i], order[j]);
            certain[a][b] = solve_dp(n, &w, Some((b, a))).0 > cost;
        }
    }
    Solution {
        order,
        cost,
        certain,
        exact: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn brute(n: usize, e: &[(usize, usize, u32)]) -> u64 {
        fn go(p: &mut Vec<usize>, k: usize, e: &[(usize, usize, u32)], best: &mut u64) {
            if k == p.len() {
                let pos = |x| p.iter().position(|&y| y == x).unwrap_or(0);
                *best = (*best).min(
                    e.iter()
                        .filter(|&&(a, b, _)| pos(a) > pos(b))
                        .map(|x| u64::from(x.2))
                        .sum(),
                );
                return;
            }
            for i in k..p.len() {
                p.swap(k, i);
                go(p, k + 1, e, best);
                p.swap(k, i);
            }
        }
        let mut best = u64::MAX;
        go(&mut (0..n).collect(), 0, e, &mut best);
        best
    }
    #[test]
    fn matches_brute_force() {
        let mut s = 7u64;
        for _ in 0..200 {
            let mut r = |m: u64| {
                s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                (s >> 33) % m
            };
            let n = 2 + r(5) as usize;
            let e: Vec<_> = (0..r(14))
                .map(|_| (r(n as u64) as usize, r(n as u64) as usize, 1 + r(9) as u32))
                .filter(|x| x.0 != x.1)
                .collect();
            assert_eq!(solve(n, &e).cost, brute(n, &e));
        }
    }
    #[test]
    fn ties_are_not_certain() {
        let s = solve(2, &[]);
        assert_eq!(s.order, vec![0, 1]);
        assert!(!s.certain[0][1]);
        assert!(solve(2, &[(1, 0, 3)]).certain[1][0]);
        assert!(!solve(2, &[(1, 0, 3), (0, 1, 3)]).certain[1][0]);
    }
    #[test]
    fn oversized_topic_abstains() {
        let s = solve(EXACT_LIMIT + 1, &[]);
        assert!(!s.exact);
        assert!(s.certain.iter().flatten().all(|c| !c));
    }
}
