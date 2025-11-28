use crate::searcher::{search_in_file, search_in_path};
use std::fs;
use std::path::PathBuf;
use crate::args::GrepperArgs;

pub fn scan_in_files(args: &GrepperArgs, input_path: &PathBuf) {
    let contents = fs::read_dir(input_path);
    let contents = contents.expect("Failed to read directory");
    let regex = args.compiled_regex();
    for entry in contents {
        let entry = entry.expect("Could not read directory entry");
        if entry.path().is_dir() && args.recursion {
            scan_in_files(args, &entry.path());
        }
        if entry.path().is_file() {
            if args.file_names {
search_in_path(&regex, &entry.path());
            }
            if args.contents {
                search_in_file(&regex, &entry.path());
            }

        }
    }
}
