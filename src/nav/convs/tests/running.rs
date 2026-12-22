//! The row's `running` rollup (REMOTE §9.31, bl-b85c): how many agents below
//! the row's own hold a driver now, at every depth of the forest.

use super::*;

/// A root at rest over a working child, a streaming grandchild and a stopped
/// sibling: the root counts the two below it and not itself; each member
/// counts only its own descent; a working procedure child counts nowhere,
/// because it is in no row.
#[test]
fn running_counts_the_working_agents_below_the_row_and_never_the_row_itself() {
    let mut titler = agent("r1-0-t-1", AgentState::InFlight, 50);
    titler.procedure = Some("user_message".into());
    let agents = [
        agent("r1-0", AgentState::Quiescent, 10),
        agent("r1-0-c-1", AgentState::Live, 20),
        agent("r1-0-c-1-g-1", AgentState::InFlight, 30),
        agent("r1-0-c-2", AgentState::Stopped, 40),
        titler,
        agent("r2-0", AgentState::Live, 5),
    ];
    let forest = super::super::expand::forest_rows(&agents, "/ws", &unseen, 100, &plain, &[]);
    let said: Vec<(&str, usize)> = forest
        .iter()
        .map(|r| (r.root_id.as_str(), r.running))
        .collect();
    assert_eq!(
        said,
        [
            ("r1-0", 2),
            ("r1-0-c-1", 1),
            ("r1-0-c-1-g-1", 0),
            ("r1-0-c-2", 0),
            ("r2-0", 0),
        ]
    );
    // The row's own agent is `stoppable`'s to say, so the two never overlap:
    // a working root with nothing under it is stoppable and counts none.
    assert!(forest[4].stoppable);
    assert!(!forest[0].stoppable);
}
