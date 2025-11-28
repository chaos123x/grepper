mod args;
mod evaluator;
mod scanner;
mod searcher;
use crate::args::GrepperArgs;
use crate::evaluator::run;
use clap::Parser;

fn main() {
    #[cfg(windows)]
    colored::control::set_override(false);
    let  args = GrepperArgs::parse();
    run(&args);
}
