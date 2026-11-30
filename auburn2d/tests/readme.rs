//! The workspace's README shows auburn2d's examples as auburn2d's README has them, where the
//! doctests run them.

/// The Rust code blocks of a Markdown file.
fn rust_blocks(markdown: &str) -> Vec<String> {
    // A checkout on Windows may end its lines with "\r\n".
    let markdown = markdown.replace("\r\n", "\n");
    markdown
        .split("```rust\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn the_workspace_readme_shows_examples_from_this_crates() {
    let dir = env!("CARGO_MANIFEST_DIR");
    // A packaged crate has no workspace around it.
    let Ok(workspace) = std::fs::read_to_string(format!("{dir}/../README.md")) else {
        return;
    };
    let ours = rust_blocks(include_str!("../README.md"));
    let theirs = rust_blocks(&workspace);
    assert!(!theirs.is_empty());
    for block in theirs {
        assert!(ours.contains(&block), "not in auburn2d's README:\n{block}");
    }
}
