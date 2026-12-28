//! The window's own filter of a list (app/ui/src/arabic.ts), run by node, to hold the server's to the same answer.

use std::path::Path;

/// For each needle, the indices of the texts the window's filter keeps, the closest first: arabic.ts's `filterable` and `filterBy`.
pub fn windows_filter(texts: &[String], needles: &[&str]) -> Vec<Vec<usize>> {
    use std::io::Write;
    let arabic = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui/src/arabic.ts");
    let script = format!(
        "const {{ filterable, filterBy }} = await import({});
         let input = ''; for await (const c of process.stdin) input += c;
         const {{ texts, needles }} = JSON.parse(input);
         const list = filterable(texts.map((t, i) => [i, t]), ([, t]) => t);
         console.log(JSON.stringify(needles.map((n) => filterBy(list, n).map(([i]) => i))));",
        serde_json::to_string(&arabic.canonicalize().unwrap().to_string_lossy()).unwrap()
    );
    let mut node = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("node, to run the window's filter");
    let input = serde_json::json!({ "texts": texts, "needles": needles }).to_string();
    node.stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = node.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
