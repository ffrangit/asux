use std::process::{Command, Output};

fn run_asux(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_asux"))
        .args(arguments)
        .output()
        .expect("failed to execute asux")
}

#[test]
fn version_prints_package_name_and_version() {
    let output = run_asux(&["--version"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("version output is not valid UTF-8"),
        "asux 0.0.0\n"
    );
}

#[test]
fn help_prints_command_name() {
    let output = run_asux(&["--help"]);

    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .expect("help output is not valid UTF-8")
            .contains("asux")
    );
}

#[test]
fn unknown_argument_exits_with_usage_error() {
    let output = run_asux(&["--unknown"]);

    assert_eq!(output.status.code(), Some(2));
}
