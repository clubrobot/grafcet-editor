use grafcet_model::*;
use std::io::{Read, Write};


pub fn generate_symbol_code(symbol: &Symbol) -> String {
    format!("#define {}(void * context) ({})\n", symbol.id, symbol.content.replace("\n", "\\\n\t")).to_string()
}

fn generate_node_code(
    id: &str,
    symbol_name: &str,
    synchronizing: bool,
    node_type: &str,
    symbol_field: &str,
    context: &str,
    grafcet: &Grafcet,
) -> Option<String> {
    let node_idx = get_node_idx(grafcet, id)?;
    let parent_code: String = (0..grafcet.adjacency_matrix.len())
        .filter(|&i| grafcet.adjacency_matrix[i][node_idx])
        .map(|i| format!("{}->addChild({});\n", get_node_id(grafcet, i), id))
        .collect();

    Some(format!(
        "auto *{id} = new {node_type}();\n\
         {id}->{symbol_field} = []{{\n    {symbol_name};\n}};\n\
         {id}->synchronizing = {synchronizing};\n\
         {id}->context = {context};\n\
         {parent_code}"
    ))
}

pub fn generate_transition_code(transition: &Transition, grafcet: &Grafcet) -> Option<String> {
    generate_node_code(
        &transition.id,
        &transition.condition_symbol.id,
        transition.synchronizing,
        "Transition",
        "condition",
        "TRANSITION_CONTEXT",
        grafcet,
    )
}

pub fn generate_step_code(step: &Step, grafcet: &Grafcet) -> Option<String> {
    generate_node_code(
        &step.id,
        &step.action_symbol.id,
        step.synchronizing,
        "Step",
        "action",
        "STEP_CONTEXT",
        grafcet,
    )
}

pub fn generate_grafcet_code_full(grafcet: &Grafcet) -> String {
    let mut code = String::new();

    code.push_str("//######################\n// Generated code\n// Everything above is kept\n//######################\n\n");
    code.push_str("#include \"Grafcet.h\"\n\n");
    code.push_str("//######################\n// Action symbol definitions\n//######################\n\n");
    for symbol in &grafcet.action_symbols {
        code.push_str(&generate_symbol_code(symbol));
    }
    code.push_str("\n");
    code.push_str("//######################\n// Condition symbol definitions\n//######################\n\n");
    for symbol in &grafcet.condition_symbols {
        code.push_str(&generate_symbol_code(symbol));
    }
    code.push_str("\n");
    code.push_str("//######################\n// Step and Transition definitions\n//######################\n\n");
    code.push_str("void build_grafcet() {\n");
    for step in &grafcet.steps {
        if let Some(step_code) = generate_step_code(step, grafcet) {
            code.push_str(&step_code);
            code.push('\n');
        }
    }

    for transition in &grafcet.transitions {
        if let Some(transition_code) = generate_transition_code(transition, grafcet) {
            code.push_str(&transition_code);
            code.push('\n');
        }
    }

    code.push_str(&format!("GLOBAL_CONTEXT->state_machine->setInitialStep({});\n", grafcet.initial_step.id));
    code.push_str("}\n");
    code.push_str("//######################\n// End of generated code\n// Everything below is kept\n//######################\n");
    code
}

pub fn write_grafcet_code_to_file(grafcet: &Grafcet, file_path: &str) -> std::io::Result<()> {
    let code = generate_grafcet_code_full(grafcet);
    let mut content = String::new();
    let file_read = std::fs::File::open(file_path);
    match file_read {
        Ok(mut file) => {
            file.read_to_string(&mut content)?;
            let start_marker = "//######################\n// Generated code\n// Everything above is kept\n//######################\n";
            let end_marker = "//######################\n// End of generated code\n// Everything below is kept\n//######################\n";
            let prefix: String;
            let mut suffix = String::new();
            if let Some(start_index) = content.find(start_marker) {
                prefix = content[..start_index].to_string();
                if let Some(end_index) = content.find(end_marker) {
                    suffix = content[end_index + end_marker.len()..].to_string();
                }
            } else {
                prefix = content.clone();
            }
            content = format!("{}{}{}", prefix, code, suffix);

        },
        Err(_) => {
            content = code;
        },
    }
    std::fs::write(file_path, content)
}