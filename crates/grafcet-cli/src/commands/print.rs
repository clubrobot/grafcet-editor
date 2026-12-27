use std::fmt::Write as FmtWrite;
use std::io;

use clap::Args;
use grafcet_model::Grafcet;

use crate::args::{Input, input_value_parser};
use crate::commands::common::read_graph;

#[derive(Debug, Clone, Args)]
pub struct PrintArgs {
    /// Fichier d'entrée GDL. Utilisez `-` pour lire depuis stdin.
    #[arg(value_name = "INPUT", value_parser = input_value_parser(), value_hint = clap::ValueHint::FilePath)]
    pub input: Input,
}

pub fn run(command: PrintArgs) -> Result<(), Box<dyn std::error::Error>> {
    let grafcet = read_graph(&command.input)?;
    print!("{}", render_graph(&grafcet)?);
    Ok(())
}

fn render_graph(grafcet: &Grafcet) -> io::Result<String> {
    let size = grafcet.steps.len() + grafcet.transitions.len();
    if grafcet.adjacency_matrix.len() != size
        || grafcet.adjacency_matrix.iter().any(|row| row.len() != size)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "cannot print graph: adjacency matrix dimensions do not match its nodes",
        ));
    }

    let initial_step = grafcet
        .steps
        .iter()
        .position(|step| step.id == grafcet.initial_step.id)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "initial step is not present in the graph",
            )
        })?;

    let mut output = String::new();
    let mut visited = vec![false; size];
    render_node(grafcet, initial_step, "", None, &mut visited, &mut output)?;

    for index in 0..size {
        if !visited[index] {
            if !output.is_empty() {
                output.push('\n');
            }
            render_node(grafcet, index, "", None, &mut visited, &mut output)?;
        }
    }

    Ok(output)
}

#[derive(Clone, Copy)]
struct EdgeStyle {
    last: bool,
    branching: bool,
    synchronizing: bool,
    points_up: bool,
}

fn render_node(
    grafcet: &Grafcet,
    node_index: usize,
    prefix: &str,
    edge: Option<EdgeStyle>,
    visited: &mut [bool],
    output: &mut String,
) -> io::Result<()> {
    let (label, synchronizing) = node_label(grafcet, node_index)?;
    if let Some(edge) = edge {
        if edge.branching {
            output.push_str(prefix);
            let branch = match (edge.synchronizing, edge.last) {
                (true, true) => "╚══ ",
                (true, false) => "╠══ ",
                (false, true) => "└── ",
                (false, false) => "├── ",
            };
            output.push_str(branch);
            if edge.points_up {
                output.push_str("^ ");
            }
        } else {
            output.push_str(prefix);
            let connector = if edge.points_up {
                "^"
            } else if edge.synchronizing {
                "║"
            } else {
                "│"
            };
            let _ = writeln!(output, "{connector}");
            output.push_str(prefix);
        }
    }
    if synchronizing {
        let _ = writeln!(output, "║ {label} ║");
    } else {
        let _ = writeln!(output, "{label}");
    }

    if visited[node_index] {
        return Ok(());
    }
    visited[node_index] = true;

    let row = &grafcet.adjacency_matrix[node_index];
    let targets: Vec<_> = row
        .iter()
        .enumerate()
        .filter_map(|(index, &connected)| connected.then_some(index))
        .collect();
    let branching = targets.len() > 1;

    for (target_position, target_index) in targets.iter().copied().enumerate() {
        let (_, target_synchronizing) = node_label(grafcet, target_index)?;
        let edge_style = EdgeStyle {
            last: target_position + 1 == targets.len(),
            branching,
            synchronizing: synchronizing || target_synchronizing,
            points_up: visited[target_index],
        };
        let child_prefix = if branching {
            format!("{prefix}{}", if edge_style.last { "    " } else { "│   " })
        } else {
            prefix.to_string()
        };
        render_node(
            grafcet,
            target_index,
            &child_prefix,
            Some(edge_style),
            visited,
            output,
        )?;
    }

    Ok(())
}

fn node_label(grafcet: &Grafcet, index: usize) -> io::Result<(String, bool)> {
    if let Some(step) = grafcet.steps.get(index) {
        return Ok((format!("* {}", step.id), step.synchronizing));
    }
    let transition_index = index.checked_sub(grafcet.steps.len()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("adjacency matrix references unknown node index {index}"),
        )
    })?;
    grafcet
        .transitions
        .get(transition_index)
        .map(|transition| (format!("[{}]", transition.id), transition.synchronizing))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("adjacency matrix references unknown node index {index}"),
            )
        })
}
