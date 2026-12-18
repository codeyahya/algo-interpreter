pub fn usage() -> &'static str {
    r#"Usage:
  algo <program.algo> [--quiet]
  algo --check <program.algo> [--diagnostics-format human|json]
  algo --version
  algo --help

Options:
  --quiet                     Suppress nonessential CLI messages
  --diagnostics-format FORMAT Print human-readable or JSON diagnostics
  -h, --help                  Show this help
  -v, --version               Show version information

Examples:
  algo program.algo
  algo --check program.algo
  algo --diagnostics-format json --check program.algo
"#
}
