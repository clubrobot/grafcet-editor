use pest::Parser;
use pest::error::Error;
use pest::iterators::Pairs;
use pest_derive::Parser;
use std::sync::Arc;

use grafcet_model::*;

pub const MIN_VERSION: u8 = 1;
pub const MAX_VERSION: u8 = 1;

#[derive(Parser)]
#[grammar = "rules.pest"]
pub struct GrafcetParser;

#[derive(Debug)]
pub enum GrafcetParsingError<'a> {
    ParserError(Error<Rule>),
    IncompleteFile,
    VersionError,
    UnknownError,
    ParsingError(&'a str),
}

pub fn parse_input(input: &str) -> Result<Pairs<'_, Rule>, GrafcetParsingError<'_>> {
    let pairs = GrafcetParser::parse(Rule::file, input)
        .map_err(GrafcetParsingError::ParserError)?;

    let version_pair = pairs
        .clone()
        .next()
        .and_then(|file| file.into_inner().next())
        .and_then(|descriptor| descriptor.into_inner().next())
        .ok_or(GrafcetParsingError::IncompleteFile)?;

    let version = version_pair
        .as_str()
        .parse::<u8>()
        .map_err(|_| GrafcetParsingError::VersionError)?;

    if !(MIN_VERSION..=MAX_VERSION).contains(&version) {
        return Err(GrafcetParsingError::VersionError);
    }

    Ok(pairs)
}

pub fn parse(input: &str) -> Result<Grafcet, GrafcetParsingError<'_>> {
    let mut ast = parse_input(input)?;

    let mut synchronizing_steps: Vec<String> = Vec::new();
    let mut transitions: Vec<Transition> = Vec::new();
    let mut steps: Vec<Step> = Vec::new();
    let mut action_symbols: Vec<Arc<Symbol>> = Vec::new();
    let mut condition_symbols: Vec<Arc<Symbol>> = Vec::new();

    let file = ast.next().ok_or(GrafcetParsingError::IncompleteFile)?;
    // Order of sections is guaranteed by the grammar.


    let _version_pair = file.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?; // We don't care since its already been checked in parse_file
    let metadata_section = file.clone().into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
    let metadata_content = metadata_section.into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
    let initial_step = metadata_content.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
    let initial_step_id = initial_step.into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?.as_str().to_string();

    let transition_symbol_section = file.clone().into_inner().nth(2).ok_or(GrafcetParsingError::IncompleteFile)?;
    for symbol in transition_symbol_section.into_inner() {
        let symbol_name = symbol.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
        let symbol_definition = symbol.into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
        condition_symbols.push(Arc::new(Symbol {
            id: symbol_name.as_str().to_string(),
            symbol_type: SymbolType::Condition,
            content: symbol_definition.as_str().to_string(),
        }));
    }

    let action_symbol_section = file.clone().into_inner().nth(3).ok_or(GrafcetParsingError::IncompleteFile)?;
    for symbol in action_symbol_section.into_inner() {
        let symbol_name = symbol.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
        let symbol_definition = symbol.into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
        action_symbols.push(Arc::new(Symbol {
            id: symbol_name.as_str().to_string(),
            symbol_type: SymbolType::Action,
            content: symbol_definition.as_str().to_string(),
        }));
    }

    let section_offset = match file.clone().into_inner().nth(4) {
        Some(section) if section.as_rule() == Rule::synchronizing_list_section => {
            for synchronization_list in section.into_inner() {
                for symbol in synchronization_list.into_inner() {
                    synchronizing_steps.push(symbol.as_str().to_string());
                }
            }
            1
        }
        _ => 0,
    };

    let transitions_section = file.clone().into_inner().nth(4 + section_offset).ok_or(GrafcetParsingError::IncompleteFile)?;
    for transition in transitions_section.into_inner() {
        let transition_name = transition.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
        let transition_definition = transition.into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
        let transition_symbol_content = condition_symbols.iter().find(|symbol| symbol.id == transition_definition.as_str()).ok_or(GrafcetParsingError::ParsingError("Transition symbol not found"))?;
        let is_synchronizing = synchronizing_steps.contains(&transition_name.as_str().to_string());
        transitions.push(Transition {
            id: transition_name.as_str().to_string(),
            condition_symbol: Arc::clone(transition_symbol_content),
            synchronizing: is_synchronizing,
        });
    }

    let steps_section = file.clone().into_inner().nth(5 + section_offset).ok_or(GrafcetParsingError::IncompleteFile)?;
    for step in steps_section.into_inner() {
        let step_name = step.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
        let step_definition = step.into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
        let step_symbol_content = action_symbols.iter().find(|symbol| symbol.id == step_definition.as_str()).ok_or(GrafcetParsingError::ParsingError("Step symbol not found"))?;
        let is_synchronizing = synchronizing_steps.contains(&step_name.as_str().to_string());
        steps.push(Step {
            id: step_name.as_str().to_string(),
            action_symbol: Arc::clone(step_symbol_content),
            synchronizing: is_synchronizing,
        });
    }

    let dim = steps.len() + transitions.len();
    let mut adjacency_matrix = vec![vec![false; dim]; dim];

    let relations_section = file.clone().into_inner().nth(6 + section_offset).ok_or(GrafcetParsingError::IncompleteFile)?;
    for relation in relations_section.into_inner() {
        let source = relation.clone().into_inner().next().ok_or(GrafcetParsingError::IncompleteFile)?;
        let target = relation.into_inner().nth(1).ok_or(GrafcetParsingError::IncompleteFile)?;
        //index is the index in steps if it is a step, or the index in transitions + the len of steps if it is a transition
        let node_index = |id: &str| {
            steps.iter().position(|step| step.id == id).or_else(|| {
                transitions
                    .iter()
                    .position(|transition| transition.id == id)
                    .map(|index| steps.len() + index)
            })
        };
        let source_index = node_index(source.as_str())
            .ok_or(GrafcetParsingError::ParsingError("Relation source node not found"))?;
        let target_index = node_index(target.as_str())
            .ok_or(GrafcetParsingError::ParsingError("Relation target node not found"))?;
        adjacency_matrix[source_index][target_index] = true;
    }
    Ok(Grafcet {
        initial_step: steps
            .iter()
            .find(|step| step.id == initial_step_id)
            .ok_or(GrafcetParsingError::ParsingError("Initial step not found"))?
            .clone(),
        transitions,
        steps,
        adjacency_matrix,
        action_symbols,
        condition_symbols,
    })
}