//! The book has a page for every built-in detector.

use std::path::Path;

#[test]
fn every_detector_has_a_page_in_the_book() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The published crate has no docs/ folder.
    let Ok(summary) = std::fs::read_to_string(root.join("docs/src/SUMMARY.md")) else {
        return;
    };
    for entry in std::fs::read_dir(root.join("src/detectors")).unwrap() {
        let file = entry.unwrap().file_name().into_string().unwrap();
        // A detector's helpers sit in a folder of its name, which is not a detector.
        let Some(name) = file.strip_suffix(".rs") else {
            continue;
        };
        let name = name.replace('_', "-");
        let page = format!("detectors/{name}.md");
        assert!(summary.contains(&page), "SUMMARY.md has no line for {page}");
    }
}
