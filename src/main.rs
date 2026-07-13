use std::fmt::format;
use std::fs::File;
use clap::builder::TypedValueParser;
use clap::Parser;
use walkdir::WalkDir;
use std::io::Write;

#[derive(Parser)]
struct Cli {
    path: std::path::PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    for entry in WalkDir::new(&args.path)
    .into_iter()
    .filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            if path.extension().map_or(false, |ext| ext == "md") {
                let md = std::fs::read_to_string(path).unwrap();
                if let Some(parent_dir) = path.parent() {
                    let new_file_path = parent_dir.join("index.html");
                    let mut new_file = File::options()
                    .create(true)
                        .append(true)
                        .open(new_file_path)?;
                    let html = markdown::to_html(&md);
                    writeln!(new_file, "{}", html)?;
                }
            }
        }
    }
    Ok(())
}