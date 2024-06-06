use rustc_lexer::{Token, TokenKind};
use walkdir::{WalkDir, DirEntry};
use std::{ffi::OsStr, fs::{File, OpenOptions}, io::{self, Read}};
use std::io::prelude::*;
// fn write_to_file(contents: &str) -> Result<(), io::Error> {
//     let mut file = File::create("/mnt/c/Users/abahrani/cregitDBExtract/rustParse/allocator-token.rs")?;
//     file.write_all(contents.as_bytes())?;
//     Ok(())
// }

fn is_rust_file(entry: &DirEntry) -> bool {
    entry.file_type().is_file() && entry.path().extension() == Some(OsStr::new("rs"))
}

fn walk_rust_files(root_path: &str) {
    for entry in WalkDir::new(root_path).into_iter().filter_map(Result::ok).filter(is_rust_file) {
        let absolute_path = entry.path().canonicalize().unwrap();
        let _ = convert_file(absolute_path.to_str().unwrap());
    }
}

fn append_to_file(out_file_path: &str, contents: &str) -> Result<(), io::Error> {
    let mut file = OpenOptions::new().append(true).open(out_file_path)?;
    file.write_all(contents.as_bytes())?;
    Ok(())
}

fn convert_file(file_path: &str) -> std::io::Result<()> {
    // Read the source code from the file
    let mut file = File::open(file_path)?;
    let _out_file = File::create(file_path.replace(".rs", ".tokenrs"))?;
    let mut source_code = String::new();
    file.read_to_string(&mut source_code)?;

    let tokens: Vec<Token> = rustc_lexer::tokenize(&source_code).collect();
    let mut ptr: usize = 0;
    for token in tokens {
        if token.kind != TokenKind::Whitespace {
            if *(&source_code[ptr..ptr+token.len].trim().is_empty()) {
                let _ = append_to_file(file_path.replace(".rs", ".tokenrs").as_str(), &format!("{:?}\n", token.kind));
            }
            else {
                let _ = append_to_file(file_path.replace(".rs", ".tokenrs").as_str(), &format!("{:?}|{}\n", token.kind, &source_code[ptr..ptr+token.len]));
            }
            
        }
        
        ptr = ptr + token.len
    }
    Ok(())
}

fn main() {
    walk_rust_files("/mnt/c/Users/abahrani/cregitDBExtract/rustParse")
}
