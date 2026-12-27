use std::io::Read;
use std::sync::Arc;
use grafcet_model::*;
use grafcet_codegen::*;

#[test]
fn test_generate_step_and_transition_code() {
    let condition_symbol = Arc::new(Symbol {
        id: "COND".to_string(),
        symbol_type: SymbolType::Condition,
        content: "return x > 0;".to_string(),
    });
    let transition = Transition {
        id: "t1".to_string(),
        condition_symbol,
        synchronizing: false,
    };
    let action_symbol = Arc::new(Symbol {
        id: "ACT".to_string(),
        symbol_type: SymbolType::Action,
        content: "do_something();".to_string(),
    });
    let step = Step {
        id: "s1".to_string(),
        action_symbol,
        synchronizing: false,
    };
    let grafcet = Grafcet {
        initial_step: step.clone(),
        transitions: vec![transition],
        steps: vec![step],
        adjacency_matrix: vec![vec![false, true], vec![false, false]],
        action_symbols: vec![],
        condition_symbols: vec![],
    };
    assert_eq!(
        generate_transition_code(&grafcet.transitions[0], &grafcet).unwrap(),
        "auto *t1 = new Transition();\n\
         t1->condition = []{\n    COND;\n};\n\
         t1->synchronizing = false;\n\
         t1->context = TRANSITION_CONTEXT;\n\
         s1->addChild(t1);\n"
    );
    assert_eq!(
        generate_step_code(&grafcet.steps[0], &grafcet).unwrap(),
        "auto *s1 = new Step();\n\
         s1->action = []{\n    ACT;\n};\n\
         s1->synchronizing = false;\n\
         s1->context = STEP_CONTEXT;\n"
    );
}

#[test]
fn test_generate_symbol_code() {
    let symbol = Symbol {
        id: "MY_SYMBOL".to_string(),
        symbol_type: SymbolType::Action,
        content: "return do_something();".to_string(),
    };
    assert_eq!(
        generate_symbol_code(&symbol),
        "#define MY_SYMBOL(void * context) (return do_something();)\n"
    );
}

#[test]
fn test_generate_state_machine_code() {
    let condition_symbol = Arc::new(Symbol {
        id: "COND".to_string(),
        symbol_type: SymbolType::Condition,
        content: "return x > 0;".to_string(),
    });
    let transition = Transition {
        id: "t1".to_string(),
        condition_symbol: condition_symbol.clone(),
        synchronizing: false,
    };
    let action_symbol = Arc::new(Symbol {
        id: "ACT".to_string(),
        symbol_type: SymbolType::Action,
        content: "do_something();".to_string(),
    });
    let step = Step {
        id: "s1".to_string(),
        action_symbol: action_symbol.clone(),
        synchronizing: false,
    };
    let grafcet = Grafcet {
        initial_step: step.clone(),
        transitions: vec![transition],
        steps: vec![step],
        adjacency_matrix: vec![vec![false, true], vec![false, false]],
        action_symbols: vec![action_symbol.clone()],
        condition_symbols: vec![condition_symbol.clone()],
    };
    //println!("{}", generate_grafcet_code_full(&grafcet));
    let mut output_file = std::fs::File::open("./tests/expected_output.cpp").expect("Should be able to open file");
    let mut reference = String::new();
    output_file.read_to_string(&mut reference).expect("Should be able to read file");
    assert_eq!(generate_grafcet_code_full(&grafcet), reference);
}
#[test]
fn test_write_grafcet_code_to_file() {
    let condition_symbol = Arc::new(Symbol {
        id: "COND".to_string(),
        symbol_type: SymbolType::Condition,
        content: "return x > 0;".to_string(),
    });
    let transition = Transition {
        id: "t1".to_string(),
        condition_symbol: condition_symbol.clone(),
        synchronizing: false,
    };
    let action_symbol = Arc::new(Symbol {
        id: "ACT".to_string(),
        symbol_type: SymbolType::Action,
        content: "do_something();".to_string(),
    });
    let step = Step {
        id: "s1".to_string(),
        action_symbol: action_symbol.clone(),
        synchronizing: false,
    };
    let grafcet = Grafcet {
        initial_step: step.clone(),
        transitions: vec![transition],
        steps: vec![step],
        adjacency_matrix: vec![vec![false, true], vec![false, false]],
        action_symbols: vec![action_symbol.clone()],
        condition_symbols: vec![condition_symbol.clone()],
    };
    write_grafcet_code_to_file(&grafcet, "./tests/generated_output.cpp").expect("Should be able to write to file");
    let generated_content = std::fs::read("./tests/generated_output.cpp").expect("Should be able to read generated file");
    let expected_content = std::fs::read("./tests/expected_output.cpp").expect("Should be able to read expected file");
    assert_eq!(generated_content, expected_content, "Generated file content should match expected content");
}