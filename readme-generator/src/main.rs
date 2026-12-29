#![cfg_attr(not(debug_assertions), deny(warnings))]

use std::fmt::Write;
use std::path::Path;
use std::process::Command;

const WORKSPACES: &[&str] = &[
    "truck-assembly",
    "truck-base",
    "truck-drafting",
    "truck-geometry",
    "truck-geotrait",
    "truck-meshalgo",
    "truck-modeling",
    "truck-platform",
    "truck-polymesh",
    "truck-rendimpl",
    "truck-shapeops",
    "truck-topology",
    "truck-stepio",
];

fn badge_url(path: &str) -> String {
    format!(
        "[![Crates.io](https://img.shields.io/crates/v/{path}.svg)]\
(https://crates.io/crates/{path}) \
[![Docs.rs](https://docs.rs/{path}/badge.svg)]\
(https://docs.rs/{path})"
    )
}

fn cargo_readme(input: Option<&Path>) -> String {
    let mut command = Command::new("cargo");
    command.args(["readme", "--no-license", "--no-title"]);
    if let Some(input) = input {
        command.arg("-i").arg(input);
    }
    let output = command.output().expect("failed to run cargo readme");
    assert!(
        output.status.success(),
        "cargo readme failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn introduction(path: &str, docs: &str) -> String {
    let description = docs.lines().next().unwrap_or_default();
    assert!(!description.is_empty(), "missing crate docs for {}", path);
    format!("# {path}\n\n{}\n\n{description}\n", badge_url(path))
}

fn append_examples(readme: &mut String) {
    if !Path::new("examples").is_dir() {
        return;
    }
    let dir = std::fs::read_dir("examples").unwrap();
    let mut dir = dir.map(|file| file.unwrap().path()).collect::<Vec<_>>();
    dir.sort();

    readme.push_str("\n## Sample Codes\n");
    for path in dir {
        let extension = path.extension();
        if extension
            .map(|e| e.to_str().unwrap() != "rs")
            .unwrap_or(true)
        {
            continue;
        }
        let filestem = path.file_stem().unwrap().to_str().unwrap();
        writeln!(readme, "\n### {filestem}\n").unwrap();
        readme.push_str(&cargo_readme(Some(&path)));
    }
}

fn main() {
    for path in WORKSPACES {
        println!("{path}");
        std::env::set_current_dir(path).unwrap();
        let mut readme = introduction(path, &cargo_readme(None));
        append_examples(&mut readme);
        std::fs::write("README.md", readme).unwrap();
        std::env::set_current_dir("..").unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_badges() {
        for name in WORKSPACES {
            let readme = introduction(name, "Summary.");
            assert!(readme.starts_with(&format!("# {name}\n\n")));
            assert!(readme.contains(&format!("https://crates.io/crates/{name}")));
            assert!(readme.contains(&format!("https://docs.rs/{name}/badge.svg")));
        }
    }

    #[test]
    fn only_the_first_line_is_used_as_the_summary() {
        for name in WORKSPACES {
            let readme = introduction(name, "Summary.\nMore details.\n\nExample.\n");
            assert_eq!(readme, introduction(name, "Summary."));
            assert!(readme.ends_with("\n\nSummary.\n"));
        }
    }
}
