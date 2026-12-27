use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grafcet-cli"))
        .args(args)
        .output()
        .expect("CLI process should start")
}

#[test]
fn supports_inspect_print_validate_and_default_compile_output() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after the epoch")
        .as_nanos();
    let input = std::env::temp_dir().join(format!("grafcet-cli-{unique}.gdl"));
    let output = input.with_extension("cpp");
    let explicit_output = input.with_file_name(format!("grafcet-cli-{unique}-explicit.cpp"));
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../grafcet-dsl/tests/test_spec");
    fs::copy(fixture, &input).expect("fixture should be copied");
    let input_arg = input.to_str().expect("temporary path should be UTF-8");

    let inspect = run_cli(&["GDL", "inspect", input_arg, "--depth", "1"]);
    assert!(inspect.status.success());
    let inspect_stdout = String::from_utf8_lossy(&inspect.stdout);
    assert!(inspect_stdout.contains("file"));
    assert!(inspect_stdout.contains("├──"));
    assert!(inspect_stdout.contains("children"));

    let print = run_cli(&["GDL", "print", input_arg]);
    assert!(print.status.success());
    let print_stdout = String::from_utf8_lossy(&print.stdout);
    assert_eq!(
        print_stdout,
        "* a1\n│\n[t1]\n│\n* a2\n│\n[t2]\n│\n* a3\n│\n[t3]\n^\n* a1\n"
    );

    let validate = run_cli(&["validate", input_arg]);
    assert!(validate.status.success());
    assert!(String::from_utf8_lossy(&validate.stdout).contains("is valid"));

    let compile = run_cli(&["compile", input_arg]);
    assert!(compile.status.success());
    assert!(
        fs::read_to_string(&output)
            .expect("default output file should be created")
            .contains("void build_grafcet()")
    );

    let explicit_output_arg = explicit_output
        .to_str()
        .expect("temporary path should be UTF-8");
    let compile = run_cli(&["compile", input_arg, "--output", explicit_output_arg]);
    assert!(compile.status.success());
    assert!(explicit_output.exists());

    fs::remove_file(input).expect("temporary input should be removed");
    fs::remove_file(output).expect("temporary output should be removed");
    fs::remove_file(explicit_output).expect("explicit output should be removed");
}

#[test]
fn graph_print_shows_divergence_synchronization_and_reverse_edges() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after the epoch")
        .as_nanos();
    let input = std::env::temp_dir().join(format!("grafcet-branches-{unique}.gdl"));
    fs::write(
        &input,
        "graphe-description-language-version 1\n\
         _metadata:\ninitial = s1;\n\
         _condition_symbols:\nC1 = {true}\nC2 = {true}\n\
         _action_symbols:\nA1 = {act1}\nA2 = {act2}\nA3 = {act3}\n\
         _synchronizing_nodes:\nt2;\n\
         _transitions:\nt1 = C1;\nt2 = C2;\n\
         _steps:\ns1 = A1;\ns2 = A2;\ns3 = A3;\n\
         _relations:\ns1 -> t1;\ns1 -> t2;\nt1 -> s1;\nt1 -> s2;\nt2 -> s3;\n",
    )
    .expect("branching graph should be written");
    let input_arg = input.to_str().expect("temporary path should be UTF-8");

    let output = run_cli(&["GDL", "print", input_arg]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("├── [t1]"));
    assert!(stdout.contains("╚══ ║ [t2] ║"));
    assert!(stdout.contains("├── ^ * s1"));
    assert!(stdout.contains("* s2"));
    assert!(stdout.contains("║\n    * s3"));

    fs::remove_file(input).expect("temporary input should be removed");
}
