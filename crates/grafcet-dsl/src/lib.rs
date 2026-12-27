#![doc = include_str!("../README.md")]
use pest::Parser;
use pest::error::Error;
use pest::iterators::Pairs;
use pest_derive::Parser;
use std::sync::Arc;

use grafcet_model::*;

/// La version minimale supportée du langage de description de graphe (GDL).
pub const MIN_VERSION: u8 = 1;
/// La version maximale supportée du langage de description de graphe (GDL).
pub const MAX_VERSION: u8 = 1;
/// La version actuelle du langage de description de graphe (GDL).
pub const CURRENT_VERSION: u8 = 1;

/// Le parser pour le langage de description de graphe (GDL).
///
/// Le parser est généré par Pest à partir de la grammaire définie dans le fichier `rules.pest`.
/// Il analyse le texte d'entrée et produit un AST représentant la structure du graphe.
#[derive(Parser)]
#[grammar = "rules.pest"]
pub struct GrafcetParser;

/// Représente les erreurs pouvant survenir lors de l'analyse d'un fichier GDL.
#[derive(Debug)]
pub enum GrafcetParsingError<'a> {
    /// Une erreur générée par le parser Pest lors de l'analyse syntaxique.
    ParserError(Error<Rule>),
    /// Une erreur indiquant que le fichier GDL est incomplet ou mal formé.
    IncompleteFile,
    /// Une erreur indiquant que la version du fichier GDL n'est pas supportée.
    VersionError,
    /// Une erreur générique indiquant qu'une erreur inconnue s'est produite.
    UnknownError,
    /// Une erreur indiquant qu'une erreur spécifique s'est produite lors de l'analyse du contenu du fichier GDL.
    ParsingError(&'a str),
}

/// Analyse le texte d'entrée grâce au parseur généré par Pest, vérifie que la version du fichier est supportée, et retourne l'AST représentant la structure du graphe.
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

/// Analyse le texte d'entrée puis construit un objet `Grafcet` représentant le graphe décrit dans le fichier GDL.
///
/// Diverses vérifications sur la structure du graphe sont effectuées, si des données ne sont pas trouvées une erreur `IncompleteFile` est retournée.
/// Si des erreurs plus précises sont détectées, une erreur `ParsingError` est retournée avec un message décrivant le problème.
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

/// Construit une représentation GDL d'un objet `Grafcet`.
pub fn export(input_graph: &Grafcet) -> String {
    let metadata_content = format!("initial = {initial_step_id}", initial_step_id = input_graph.initial_step.id);
    let mut condition_symbols_string = String::new();
    input_graph.condition_symbols.iter().for_each(|symbol| {
        condition_symbols_string.push_str(&format!("{id} = {{{content}}}\n", id = symbol.id, content = symbol.content));
    });
    let mut action_symbols_string = String::new();
    input_graph.action_symbols.iter().for_each(|symbol| {
        action_symbols_string.push_str(&format!("{id} = {{{content}}}\n", id = symbol.id, content = symbol.content));
    });
    let synchronizing_steps_section_head = "_synchronizing_steps:\n".to_string();
    let mut synchronizing_steps_content = String::new();
    input_graph.steps.iter().filter(|step| step.synchronizing).for_each(|step| {
        synchronizing_steps_content.push_str(&format!("{id},", id = step.id));
    });
    input_graph.transitions.iter().filter(|transition| transition.synchronizing).for_each(|transition| {
        synchronizing_steps_content.push_str(&format!("{id},", id = transition.id));
    });
    let mut synchronizing_steps_section = String::new();
    if !synchronizing_steps_content.is_empty() {
        synchronizing_steps_section.push_str(&synchronizing_steps_section_head);
        synchronizing_steps_section.push_str(&synchronizing_steps_content);
        synchronizing_steps_section.pop();
        synchronizing_steps_section.push_str(";\n");
    }
    let mut transitions_string = String::new();
    input_graph.transitions.iter().for_each(|transition| {
       transitions_string.push_str(&format!("{id} = {symbol_id};\n", id = transition.id, symbol_id = transition.condition_symbol.id));
    });
    let mut steps_string = String::new();
    input_graph.steps.iter().for_each(|step| {
        steps_string.push_str(&format!("{id} = {symbol_id};\n", id = step.id, symbol_id = step.action_symbol.id));
    });
    let mut relations_string = String::new();
    for (i, row) in input_graph.adjacency_matrix.iter().enumerate() {
        for (j, &value) in row.iter().enumerate() {
            if value {

                let source = get_node_id(input_graph, i);
                let target = get_node_id(input_graph, j);
                relations_string.push_str(&format!("{source} -> {target};\n", source = source, target = target));
            }
        }
    }
    format!(
r###"graphe-description-language-version {version_number}

_metadata:
{metadata_content}

_condition_symbols:
{condition_symbols}
_action_symbols:
{action_symbols}
{synchronizing_steps_section}
_transitions:
{transitions}
_steps:
{steps}
_relations:
{relations}"###,
        version_number = CURRENT_VERSION,
        metadata_content = metadata_content,
        condition_symbols = condition_symbols_string,
        action_symbols = action_symbols_string,
        synchronizing_steps_section = synchronizing_steps_section,
        transitions = transitions_string,
        steps = steps_string,
        relations = relations_string
    )
}