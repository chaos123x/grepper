use clap::Parser;
use std::path::PathBuf;
use regex::{Regex, escape};

#[derive(Parser)]
#[command( about="Ultimate grep tool in rust", long_about = None)]
pub struct GrepperArgs {
    pub  input:  String ,
    #[arg(short, long, help = "Use recursion" )]
    pub recursion: bool,
    #[arg(short, long, help = "Use regular expression from input" )]
    pub expression: bool,
    #[arg(short, long, help = "Search for file names" )]
    pub file_names: bool,
    #[arg(short, long, help = "Search in file contents" )]
    pub contents: bool,
    #[arg(short, long, value_name = "SEARCH_PATH")]
    pub path: Option<PathBuf>,
}
impl GrepperArgs {
    pub fn compiled_regex(&self) -> Regex {
        if self.expression {
            Regex::new(&self.input).expect("Invalid regex")
        } else {
            let escaped_regex = escape(&self.input);
            Regex::new(&escaped_regex).expect("Invalid input")
        }

    }
}