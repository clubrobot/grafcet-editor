use std::fs;
use std::io::{self, Read};

use crate::args::Input;
use grafcet_dsl::{GrafcetParsingError, parse};
use grafcet_model::Grafcet;
use grafcet_validator::validate;

pub fn read_input(input: &Input) -> io::Result<String> {
    let mut content = String::new();
    match input {
        Input::Stdin => io::stdin().read_to_string(&mut content)?,
        Input::Path(path) => fs::File::open(path)?.read_to_string(&mut content)?,
    };
    Ok(content)
}

pub fn read_graph(input: &Input) -> Result<Grafcet, Box<dyn std::error::Error>> {
    let source = read_input(input)?;
    Ok(parse(&source).map_err(parse_error)?)
}

pub fn parse_error(error: GrafcetParsingError<'_>) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("failed to parse GDL: {error:?}"),
    )
}

pub fn validate_graph(grafcet: &Grafcet) -> io::Result<()> {
    validate(grafcet).map_err(|errors| {
        let details = errors
            .iter()
            .map(|error| format!("{error:?}"))
            .collect::<Vec<_>>()
            .join("\n  ");
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("GRAFCET validation failed:\n  {details}"),
        )
    })
}
