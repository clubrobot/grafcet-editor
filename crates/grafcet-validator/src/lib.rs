#![doc = include_str!("../README.md")]
use grafcet_model::{Grafcet, Symbol, SymbolType};

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    UndefinedSymbol {
        node_id: String,
        symbol_id: String,
    },
    WrongSymbolType {
        node_id: String,
        symbol_id: String,
    },
    InvalidAdjacencyMatrix {
        expected_size: usize,
        actual_rows: usize,
        invalid_rows: Vec<(usize, usize)>,
    },
    ConsecutiveActionNodes {
        first: String,
        second: String,
    },
}

/// Valide un graphe en vérifiant que deux actions ne sont pas directement connectés,
/// que tous les symboles sont déclarés et que la matrice d'adjacence est bien formée.
///
pub fn validate(grafcet: &Grafcet) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    for step in &grafcet.steps {
        let symbol = &step.action_symbol;
        if !has_type(symbol, &SymbolType::Action) {
            errors.push(ValidationError::WrongSymbolType {
                node_id: step.id.clone(),
                symbol_id: symbol.id.clone(),
            });
        } else if !is_declared(symbol, &grafcet.action_symbols, &SymbolType::Action) {
            errors.push(ValidationError::UndefinedSymbol {
                node_id: step.id.clone(),
                symbol_id: symbol.id.clone(),
            });
        }
    }

    for transition in &grafcet.transitions {
        let symbol = &transition.condition_symbol;
        if !has_type(symbol, &SymbolType::Condition) {
            errors.push(ValidationError::WrongSymbolType {
                node_id: transition.id.clone(),
                symbol_id: symbol.id.clone(),
            });
        } else if !is_declared(symbol, &grafcet.condition_symbols, &SymbolType::Condition) {
            errors.push(ValidationError::UndefinedSymbol {
                node_id: transition.id.clone(),
                symbol_id: symbol.id.clone(),
            });
        }
    }

    let size = grafcet.steps.len() + grafcet.transitions.len();
    let invalid_rows: Vec<_> = grafcet
        .adjacency_matrix
        .iter()
        .enumerate()
        .filter_map(|(index, row)| (row.len() != size).then_some((index, row.len())))
        .collect();

    if grafcet.adjacency_matrix.len() != size || !invalid_rows.is_empty() {
        errors.push(ValidationError::InvalidAdjacencyMatrix {
            expected_size: size,
            actual_rows: grafcet.adjacency_matrix.len(),
            invalid_rows,
        });
    } else {
        // Matrix indices list steps first, so this checks only direct step-to-step edges.
        for (from, row) in grafcet
            .adjacency_matrix
            .iter()
            .take(grafcet.steps.len())
            .enumerate()
        {
            for (to, &connected) in row.iter().take(grafcet.steps.len()).enumerate() {
                if connected {
                    errors.push(ValidationError::ConsecutiveActionNodes {
                        first: grafcet.steps[from].id.clone(),
                        second: grafcet.steps[to].id.clone(),
                    });
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Vérifie si le symbole a le type attendu.
fn has_type(symbol: &Symbol, expected_type: &SymbolType) -> bool {
    match expected_type {
        SymbolType::Action => matches!(&symbol.symbol_type, &SymbolType::Action),
        SymbolType::Condition => matches!(&symbol.symbol_type, &SymbolType::Condition),
    }
}

/// Vérifie si le symbole est déclaré dans la liste des déclarations et a le type attendu.
fn is_declared(
    symbol: &Symbol,
    declarations: &[std::sync::Arc<Symbol>],
    expected_type: &SymbolType,
) -> bool {
    declarations
        .iter()
        .any(|declaration| declaration.id == symbol.id && has_type(declaration, expected_type))
}
