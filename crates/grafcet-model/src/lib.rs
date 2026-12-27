use std::sync::Arc;

pub struct Grafcet {
    pub initial_step: Step,
    pub transitions: Vec<Transition>,
    pub steps: Vec<Step>,
    pub adjacency_matrix: Vec<Vec<bool>>,
    pub action_symbols: Vec<Arc<Symbol>>,
    pub condition_symbols: Vec<Arc<Symbol>>,
}

pub enum Node {
    Step(Step),
    Transition(Transition),
}

pub fn get_node_id(input_graph: &Grafcet, index: usize) -> &str {
    if index >= input_graph.steps.len() {
        &input_graph.transitions[index - input_graph.steps.len()].id
    } else {
        &input_graph.steps[index].id
    }
}

pub fn get_node_idx(input_graph: &Grafcet, node_id: &str) -> Option<usize> {
    for (i, step) in input_graph.steps.iter().enumerate() {
        if step.id == node_id {
            return Some(i);
        }
    }
    for (i, transition) in input_graph.transitions.iter().enumerate() {
        if transition.id == node_id {
            return Some(i + input_graph.steps.len());
        }
    }
    None
}

#[derive(Clone)]
pub struct Step {
    pub id: String,
    pub action_symbol: Arc<Symbol>,
    pub synchronizing: bool,
}

pub struct Transition {
    pub id: String,
    pub condition_symbol: Arc<Symbol>,
    pub synchronizing: bool,
}

pub enum SymbolType {
    Action,
    Condition,
}

pub struct Symbol {
    pub id: String,
    pub symbol_type: SymbolType,
    pub content: String,
}