use std::sync::Arc;

use grafcet_model::{Grafcet, Step, Symbol, SymbolType, Transition};
use grafcet_validator::{ValidationError, validate};

fn valid_grafcet() -> Grafcet {
    let action_symbol = Arc::new(Symbol {
        id: "ACT".to_string(),
        symbol_type: SymbolType::Action,
        content: "run_action();".to_string(),
    });
    let condition_symbol = Arc::new(Symbol {
        id: "COND".to_string(),
        symbol_type: SymbolType::Condition,
        content: "is_ready()".to_string(),
    });
    let first_step = Step {
        id: "s1".to_string(),
        action_symbol: Arc::clone(&action_symbol),
        synchronizing: false,
    };
    let second_step = Step {
        id: "s2".to_string(),
        action_symbol: Arc::clone(&action_symbol),
        synchronizing: false,
    };

    Grafcet {
        initial_step: first_step.clone(),
        transitions: vec![Transition {
            id: "t1".to_string(),
            condition_symbol: Arc::clone(&condition_symbol),
            synchronizing: false,
        }],
        steps: vec![first_step, second_step],
        // s1 -> t1 -> s2; indices list steps before transitions.
        adjacency_matrix: vec![
            vec![false, false, true],
            vec![false, false, false],
            vec![false, true, false],
        ],
        action_symbols: vec![action_symbol],
        condition_symbols: vec![condition_symbol],
    }
}

#[test]
fn accepts_step_transition_step_sequence_with_declared_symbols() {
    assert_eq!(validate(&valid_grafcet()), Ok(()));
}

#[test]
fn rejects_directly_connected_action_nodes() {
    let mut grafcet = valid_grafcet();
    grafcet.adjacency_matrix[0][1] = true;

    let errors = validate(&grafcet).unwrap_err();
    assert!(errors.contains(&ValidationError::ConsecutiveActionNodes {
        first: "s1".to_string(),
        second: "s2".to_string(),
    }));
}

#[test]
fn reports_undeclared_symbols_and_wrong_symbol_types() {
    let mut grafcet = valid_grafcet();
    let action_symbol = Arc::clone(&grafcet.action_symbols[0]);
    grafcet.action_symbols.clear();
    grafcet.transitions[0].condition_symbol = action_symbol;

    let errors = validate(&grafcet).unwrap_err();
    assert!(errors.contains(&ValidationError::UndefinedSymbol {
        node_id: "s1".to_string(),
        symbol_id: "ACT".to_string(),
    }));
    assert!(errors.contains(&ValidationError::WrongSymbolType {
        node_id: "t1".to_string(),
        symbol_id: "ACT".to_string(),
    }));
}

#[test]
fn reports_malformed_adjacency_matrix_without_panicking() {
    let mut grafcet = valid_grafcet();
    grafcet.adjacency_matrix.pop();

    let errors = validate(&grafcet).unwrap_err();
    assert!(errors.contains(&ValidationError::InvalidAdjacencyMatrix {
        expected_size: 3,
        actual_rows: 2,
        invalid_rows: Vec::new(),
    }));
}
