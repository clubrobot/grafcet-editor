use std::sync::Arc;

pub struct Grafcet {
    pub initial_step: Step,
    pub transitions: Vec<Transition>,
    pub steps: Vec<Step>,
    pub adjacency_matrix: Vec<Vec<bool>>,
    pub action_symbols: Vec<Arc<Symbol>>,
    pub condition_symbols: Vec<Arc<Symbol>>,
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