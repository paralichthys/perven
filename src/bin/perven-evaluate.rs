#[path = "../evaluation.rs"]
mod evaluation;

use std::{env, path::PathBuf, process};

fn main() {
    let mut manifest = PathBuf::from("evaluation/datasets/v1/manifest.json");
    let mut output_dir = PathBuf::from("evaluation/reports");
    let mut arguments = env::args().skip(1);

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--manifest" => {
                let Some(path) = arguments.next() else {
                    fail("--manifest requires a path");
                };
                manifest = PathBuf::from(path);
            }
            "--output-dir" => {
                let Some(path) = arguments.next() else {
                    fail("--output-dir requires a path");
                };
                output_dir = PathBuf::from(path);
            }
            "--help" | "-h" => {
                println!(
                    "Usage: cargo run --bin perven-evaluate -- [--manifest PATH] [--output-dir DIR]"
                );
                return;
            }
            _ => fail(&format!("unknown argument: {argument}")),
        }
    }

    match evaluation::run(&manifest, &output_dir) {
        Ok(0) => println!(
            "Evaluation complete. Reports: {}/evaluation.json and {}/evaluation.md",
            output_dir.display(),
            output_dir.display()
        ),
        Ok(failures) => {
            eprintln!(
                "Evaluation wrote reports with {failures} golden mismatches. See {}/evaluation.md",
                output_dir.display()
            );
            process::exit(1);
        }
        Err(error) => fail(&error),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("perven-evaluate: {message}");
    process::exit(2);
}
