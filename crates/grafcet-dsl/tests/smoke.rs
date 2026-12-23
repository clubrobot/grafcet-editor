use std::fs::File;
use std::io::Read;
use grafcet_dsl::*;

#[test]
fn test_pest_parse_file(){
    let mut file = File::open("./tests/test_spec").expect("Should be able to open file");
    let mut content = String::new();
    file.read_to_string(&mut content).expect("Should be able to read file");
    let out = parse_input(content.as_str());
    out.expect("Should parse correctly");
}

#[test]
fn test_parse_into_grafcet(){
    let mut file = File::open("./tests/test_spec").expect("Should be able to open file");
    let mut content = String::new();
    file.read_to_string(&mut content).expect("Should be able to read file");
    let out = parse(content.as_str());
    out.expect("Should parse correctly");
}