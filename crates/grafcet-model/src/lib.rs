#![doc = include_str!("../README.md")]
use std::sync::Arc;

/// Représente un graphe de Grafcet.
pub struct Grafcet {
    /// L'étape initiale du Grafcet.
    pub initial_step: Step,
    /// La liste des transitions du Grafcet.
    pub transitions: Vec<Transition>,
    /// La liste des étapes du Grafcet.
    pub steps: Vec<Step>,
    /// La matrice d'adjacence du Grafcet.
    pub adjacency_matrix: Vec<Vec<bool>>,
    /// La liste des symboles d'action du Grafcet.
    pub action_symbols: Vec<Arc<Symbol>>,
    /// La liste des symboles de condition du Grafcet.
    pub condition_symbols: Vec<Arc<Symbol>>,
}

/// Représente un nœud dans le graphe de Grafcet, qui peut être soit une étape, soit une transition.
pub enum Node {
    /// Un nœud représentant une étape.
    Step(Step),
    /// Un nœud représentant une transition.
    Transition(Transition),
}

/// Récupère l'identifiant du nœud à partir de son index dans le graphe.
pub fn get_node_id(input_graph: &Grafcet, index: usize) -> &str {
    if index >= input_graph.steps.len() {
        &input_graph.transitions[index - input_graph.steps.len()].id
    } else {
        &input_graph.steps[index].id
    }
}

/// Récupère l'index du nœud à partir de son identifiant dans le graphe.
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

/// Représente une étape dans le graphe de Grafcet.
#[derive(Clone)]
pub struct Step {
    /// L'identifiant unique de l'étape.
    pub id: String,
    /// Le symbole d'action associé à l'étape.
    pub action_symbol: Arc<Symbol>,
    /// Indique si l'étape est synchronisante.
    pub synchronizing: bool,
}

/// Représente une transition dans le graphe de Grafcet.
pub struct Transition {
    /// L'identifiant unique de la transition.
    pub id: String,
    /// Le symbole de condition associé à la transition.
    pub condition_symbol: Arc<Symbol>,
    /// Indique si la transition est synchronisante.
    pub synchronizing: bool,
}

/// Représente le type d'un symbole dans le graphe de Grafcet.
pub enum SymbolType {
    /// Un symbole d'action.
    Action,
    /// Un symbole de condition.
    Condition,
}

/// Représente un symbole dans le graphe de Grafcet.
pub struct Symbol {
    /// L'identifiant unique du symbole.
    pub id: String,
    /// Le type du symbole (action ou condition).
    pub symbol_type: SymbolType,
    /// Le contenu du symbole, qui peut être du code ou une expression.
    pub content: String,
}