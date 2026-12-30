//! Dependency context. Ruvnet `ruvector-dag` owns acyclicity and reachability of "relies on" edges.
use bs_reference::{Reference, Relation};
use ruvector_dag::{OperatorNode, OperatorType, QueryDag};

/// Acyclic reliance graph plus the references that would have closed a cycle.
pub struct Dependencies {
    dag: QueryDag,
    ids: Vec<usize>,
    /// `(dependent, dependency)` pairs rejected as circular.
    pub cycles: Vec<(usize, usize)>,
}

/// Build the graph for `claims` claim nodes.
pub fn build(claims: usize, refs: &[Reference]) -> Dependencies {
    let mut dag = QueryDag::new();
    let ids: Vec<usize> = (0..claims)
        .map(|i| {
            dag.add_node(OperatorNode::new(
                i,
                OperatorType::SeqScan {
                    table: i.to_string(),
                },
            ))
        })
        .collect();
    let mut cycles = Vec::new();
    for r in refs.iter().filter(|r| r.relation == Relation::ReliesOn) {
        if let Some(to) = r.to {
            if dag.add_edge(ids[to], ids[r.from]).is_err() {
                cycles.push((r.from, to));
            }
        }
    }
    Dependencies { dag, ids, cycles }
}

impl Dependencies {
    /// Every claim that directly or transitively relies on `claim`, sorted.
    pub fn dependents(&self, claim: usize) -> Vec<usize> {
        let Some(&node) = self.ids.get(claim) else {
            return Vec::new();
        };
        let found = self.dag.descendants(node);
        (0..self.ids.len())
            .filter(|&i| found.contains(&self.ids[i]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dep(from: usize, to: usize) -> Reference {
        Reference {
            from,
            to: Some(to),
            phrase: String::new(),
            relation: Relation::ReliesOn,
        }
    }
    #[test]
    fn transitive_dependents_and_cycle_rejection() {
        let g = build(3, &[dep(1, 0), dep(2, 1), dep(0, 2)]);
        assert_eq!(g.dependents(0), vec![1, 2]);
        assert_eq!(g.cycles, vec![(0, 2)]);
        assert!(g.dependents(9).is_empty());
    }
}
