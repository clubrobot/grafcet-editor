use grafcet_dsl::*;
use std::fs::File;
use std::io::Read;

#[test]
fn test_pest_parse_file(){
    let mut file = File::open("./tests/test_spec").expect("Should be able to open file");
    let mut content = String::new();
    file.read_to_string(&mut content).expect("Should be able to read file");
    parse_input(content.as_str()).expect("Should parse correctly");
}

#[test]
fn test_parse_into_grafcet(){
    let mut file = File::open("./tests/test_spec").expect("Should be able to open file");
    let mut content = String::new();
    file.read_to_string(&mut content).expect("Should be able to read file");
    parse(content.as_str()).expect("Should parse correctly");
}

#[test]
fn test_export_grafcet(){
    let mut input_file = File::open("./tests/test_spec").expect("Should be able to open file");
    let mut input_content = String::new();
    input_file.read_to_string(&mut input_content).expect("Should be able to read file");
    let grafcet = parse(input_content.as_str()).expect("Should parse correctly");
    let out = export(&grafcet);
    let mut output_file = File::open("./tests/output_spec").expect("Should be able to open file");
    let mut reference = String::new();
    output_file.read_to_string(&mut reference).expect("Should be able to read file");
    assert_eq!(out, reference, "Generated export should be identical to reference.")
}