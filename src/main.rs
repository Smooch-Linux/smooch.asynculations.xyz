/*
    webtemplater is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    webtemplater is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with <program>.  If not, see <https://www.gnu.org/licenses/>.
 */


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

    let template = "template.tl";
    let template_path = args.path.join(template);

    let template_content = if template_path.exists() {
        Some(std::fs::read_to_string(template_path)?)
    } else {
        None
    };
    let mut nav_builder = String::new();
    nav_builder.push_str("<nav><ul>\n");
    for entry in WalkDir::new(&args.path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
            let md = std::fs::read_to_string(path)?;
            let html_content = markdown::to_html(&md);

            if let Some(parent_dir) = path.parent() {
                let new_path = parent_dir.join("index.html");
                let mut new_file = File::options()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .append(false)
                    .open(new_path)?;
                if let Some(ref template_str) = template_content.as_ref()
                {
                    {
                        {
                            for entry in WalkDir::new(&args.path) {
                                let path = entry?.into_path();
                                if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
                                    if let Ok(relative_path) = path.strip_prefix(&args.path) {
                                        if let Some(parent_dir) = path.parent() {
                                            let parent_str = parent_dir.to_string_lossy();
                                            if parent_str.is_empty() {

                                            } else {
                                                let url_path = parent_str.replace("\\", "/");
                                                if let Some(dir_name) = parent_dir.file_name(){
                                                    let display_name = dir_name.to_string_lossy();

                                                    let link_html = format!("  <li><a href=\"{}\">{}</a></li>", url_path.replace("wiki", ""), display_name);
                                                    if !nav_builder.contains(&link_html) {
                                                        nav_builder.push_str(&link_html);
                                                    }
                                                }

                                            }
                                        }
                                    }
                                }
                            }
                            nav_builder.push_str("</ul> </nav>\n" );
                            let nav_html = template_str.replace("{{nav}}", nav_builder.as_str());
                            let final_html = nav_html.replace("{{content}}", &html_content);
                            writeln!(&mut new_file, "{}", final_html)?;
                        }
                    }

                } else {
                    eprintln!("Template content missing.")
                }
            }
        }
    }
    Ok(())
}
