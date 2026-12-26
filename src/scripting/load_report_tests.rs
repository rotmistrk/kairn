// Marker for mcp-lint: #[cfg(test)]
use std::path::Path;

use rusticle::interpreter::Interpreter;

use super::eval_reporting;

#[test]
fn an_error_inside_a_command_is_reported_at_its_own_line() {
    let mut interp = Interpreter::new();
    let script = "set a 1\nif {1} {\n  set b 2\n  nosuch 1\n}\nset c 3\n";
    let errors = eval_reporting(&mut interp, Path::new("x.tcl"), script);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("x.tcl:4: "), "{errors:?}");
    assert!(interp.get_var("c").is_some(), "the rest of the file still runs");
}

#[test]
fn a_one_line_error_keeps_its_line() {
    let mut interp = Interpreter::new();
    let errors = eval_reporting(&mut interp, Path::new("x.tcl"), "set a 1\n\nnosuch 1\n");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("x.tcl:3: "), "{errors:?}");
}

#[test]
fn a_mistyped_word_alone_is_reported() {
    let mut interp = Interpreter::new();
    let errors = eval_reporting(&mut interp, Path::new("x.tcl"), "set a 1\nsett_b\nset c 3\n");
    assert_eq!(errors, ["x.tcl:2: invalid command name \"sett_b\""]);
    assert!(interp.get_var("c").is_some(), "the rest of the file still runs");
}
