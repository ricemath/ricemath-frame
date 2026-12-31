//! Generated number forms inherit the documentation of their plain functions.

use std::process::Command;

// Given generated exports and a handwritten ratio name, when PHP reads the root, then it
// excludes only the names declared in generated files and keeps handwritten coverage.
#[test]
fn php_reader_excludes_generated_declarations_only() {
    let script = r#"
import re
import runpy
from pathlib import Path

reader = runpy.run_path('tools/gen_php.py')['root_functions']
names = {
    name
    for path in Path('src/generated').glob('*.rs')
    for name in re.findall(r'^pub (?:const )?fn (\w+)', path.read_text(), re.MULTILINE)
}
assert names, 'the regression must exercise generated declarations'
exports = 'pub use sample::{handwritten_ratio, handwritten_f32, ' + ', '.join(sorted(names)) + '};'
actual = reader(exports)
assert actual == ['handwritten_ratio', 'handwritten_f32'], actual
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
