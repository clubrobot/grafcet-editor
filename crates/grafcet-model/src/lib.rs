pub struct Grafcet {
    pub initial_step: Step,
    pub transitions: Vec<Transition>,
    pub steps: Vec<Step>,
    pub adjacency_matrix: Vec<Vec<bool>>,
    pub action_symbols: Vec<Symbol>,
    pub condition_symbols: Vec<Symbol>,
}

pub struct Step {
    pub id: String,
    pub action_symbol: Symbol,
    pub synchronizing: bool,
}

pub struct Transition {
    pub id: String,
    pub condition_symbol: Symbol,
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