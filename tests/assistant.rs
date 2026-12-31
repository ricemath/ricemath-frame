//! Assistant metadata checks use the Python API and its packaged resource.
use std::process::Command;

fn python(arguments: &[&str]) {
    let root = env!("CARGO_MANIFEST_DIR");
    // The core test stage precedes the C library build; the assistant gate runs unconditionally.
    if !std::path::Path::new(root)
        .join("target/release/libricemath_frame_capi.so")
        .is_file()
    {
        return;
    }
    assert!(
        std::path::Path::new(root)
            .join("tools/check_assistant.py")
            .is_file()
    );
    let status = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env(
            "RICEMATH_FRAME_LIB",
            format!("{root}/target/release/libricemath_frame_capi.so"),
        )
        .status()
        .expect("run Python assistant checker");
    assert!(status.success(), "assistant metadata check failed");
}

// Given an omitted function or changed result, the checker names the fault.
#[test]
fn assistant_rejects_missing_entry_and_wrong_result() {
    python(&["tools/check_assistant.py", "pyrmathframe", "--self-test"]);
}

// Given every example and question, the API result matches and the target ranks in the top three.
#[test]
fn assistant_examples_and_questions() {
    python(&["tools/check_assistant.py", "pyrmathframe"]);
}

// Given the Python package, its importlib resource equals the documented catalog.
#[test]
fn assistant_packaged_resource() {
    python(&[
        "-c",
        "from importlib.resources import files; from pathlib import Path; \
         assert files('pyrmathframe').joinpath('assistant.json').read_bytes() == \
         Path('docs/assistant/functions.json').read_bytes()",
    ]);
}

// Given nested outputs, changed written lists, and a missing export, checks detect each fault.
#[test]
fn assistant_checker_handles_nested_and_written_outputs() {
    python(&[
        "-c",
        "import copy, json, sys; from collections import namedtuple; from pathlib import Path; \
         sys.path.insert(0, 'tools'); import check_assistant as c; import pyrmathframe as p; \
         record = namedtuple('Record', 'values label'); \
         assert c.simple(record([record([1.0], 'inner')], 'outer')) == \
         {'values': [{'values': [1.0], 'label': 'inner'}], 'label': 'outer'}; \
         data = json.loads(Path(c.DATA).read_text()); functions = c.public(p); \
         groups = {g['id'] for g in data['groups']}; \
         entry = copy.deepcopy(next(e for e in data['functions'] \
         if e['function'] == 'frame_solve')); \
         original = copy.deepcopy(entry); \
         assert c.same(c.run(functions['frame_solve'], entry), entry['example']['result']); \
         assert entry == original; \
         entry['example']['result']['disp'][4] += 1; \
         assert any('the example' in e for e in c.check_entry(entry, functions, groups)); \
         assert not c.same({'x': [1.0]}, {'x': [2.0]}); \
         assert not c.same([1.0], [1.0, 2.0]); \
         assert c.same([1.0], [1.0 + 1e-14]); \
         assert 'frame_solve_f32' not in functions; \
         assert 'public' not in functions; \
         assert not c.search(data['functions'], 'zzzzzzzz')",
    ]);
}
