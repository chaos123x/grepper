use crate::args::GrepperArgs;
use crate::scanner::scan_in_files;

pub fn run(args: &GrepperArgs) {
    if let Some(path) = &args.path {
        scan_in_files(&args, path)
    } else {
        let current_dir = std::env::current_dir().unwrap();
        scan_in_files(&args, &current_dir);
    }
}
