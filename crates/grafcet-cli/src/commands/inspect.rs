use std::fmt::Write as FmtWrite;

use clap::Args;
use grafcet_dsl::{Rule, parse_input};
use pest::iterators::{Pair, Pairs};

use crate::args::{Input, input_value_parser};
use crate::commands::common::{parse_error, read_input};

#[derive(Debug, Clone, Args)]
pub struct InspectArgs {
    /// Fichier d'entrée GDL. Utilisez `-` pour lire depuis stdin.
    #[arg(value_name = "INPUT", value_parser = input_value_parser(), value_hint = clap::ValueHint::FilePath)]
    pub input: Input,
    /// Limite la profondeur de l'inspection de l'arbre syntaxique.
    #[arg(long, value_name = "DEPTH")]
    pub depth: Option<usize>,
}

pub fn run(command: InspectArgs) -> Result<(), Box<dyn std::error::Error>> {
    let input = read_input(&command.input)?;
    let ast = parse_input(&input).map_err(parse_error)?;
    print!("{}", format_ast(ast, command.depth));
    Ok(())
}

fn format_ast(pairs: Pairs<'_, Rule>, max_depth: Option<usize>) -> String {
    let mut output = String::new();
    let roots: Vec<_> = pairs.collect();
    for (index, pair) in roots.iter().enumerate() {
        write_pair(
            &mut output,
            pair.clone(),
            "",
            index + 1 == roots.len(),
            0,
            max_depth,
        );
    }
    output
}

fn write_pair(
    output: &mut String,
    pair: Pair<'_, Rule>,
    prefix: &str,
    is_last: bool,
    depth: usize,
    max_depth: Option<usize>,
) {
    let children: Vec<_> = pair.clone().into_inner().collect();

    if depth == 0 {
        let _ = write!(output, "{:?}", pair.as_rule());
    } else {
        let branch = if is_last { "└── " } else { "├── " };
        let _ = write!(output, "{prefix}{branch}{:?}", pair.as_rule());
    }

    if children.is_empty() {
        let _ = writeln!(output, " = {:?}", pair.as_str());
        return;
    }
    if max_depth.is_some_and(|max_depth| depth >= max_depth) {
        let _ = writeln!(output, " ... ({} children)", children.len());
        return;
    }

    output.push('\n');
    let child_prefix = if depth == 0 {
        String::new()
    } else if is_last {
        format!("{prefix}    ")
    } else {
        format!("{prefix}│   ")
    };
    for (index, child) in children.iter().enumerate() {
        write_pair(
            output,
            child.clone(),
            &child_prefix,
            index + 1 == children.len(),
            depth + 1,
            max_depth,
        );
    }
}
