use colored::Colorize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use regex::Regex;
pub fn search_in_file(regex: &Regex, file_path: &PathBuf) {
    let file = match File::open(file_path) {
        Ok(f) => f,
        Err(_) => return,
    };
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let  line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
     match search_in_string(&regex, &line) {
          Some(str) => println!("{}: {}",file_path.display(),  str),
         None => continue,
        }
    }
}
pub fn search_in_path(regex: &Regex, path: &PathBuf) {
    let path_str = match path.to_str() {
        Some(p) => p,
        None => return,
    };
    match search_in_string(regex, &path_str.to_string()) {
        Some(str) => println!("{}", str),
        None => return,
    }
}
pub fn search_in_string( regex: &Regex, line: &String) -> Option<String> {
    let mut new_line = line.clone();

        for mat in regex.find_iter(&line) {
            let matched = mat.as_str();
            let highlighted = matched.on_yellow().to_string();
            new_line = new_line.replace(matched, &highlighted);
        }
    if regex.is_match(&line) {
           return new_line.into();
        }

    None
}