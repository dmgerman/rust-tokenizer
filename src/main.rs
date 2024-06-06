use rustc_lexer::{Token, TokenKind};
use std::{fs::{File, OpenOptions}, io::{self, Read}};
use std::io::prelude::*;

// fn write_to_file(contents: &str) -> Result<(), io::Error> {
//     let mut file = File::create("/mnt/c/Users/abahrani/cregitDBExtract/rustParse/allocator-token.rs")?;
//     file.write_all(contents.as_bytes())?;
//     Ok(())
// }

fn append_to_file(contents: &str) -> Result<(), io::Error> {
    let mut file = OpenOptions::new().append(true).open("/mnt/c/Users/abahrani/cregitDBExtract/rustParse/allocator-token.rs")?;
    file.write_all(contents.as_bytes())?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    let _out_file = File::create("/mnt/c/Users/abahrani/cregitDBExtract/rustParse/allocator-token.rs")?;
    // Read the source code from the file
    let mut file = File::open("/mnt/c/Users/abahrani/cregitDBExtract/rustParse/allocator.rs")?;
    let mut source_code = String::new();
    file.read_to_string(&mut source_code)?;

    let tokens: Vec<Token> = rustc_lexer::tokenize(&source_code).collect();
    let mut ptr: usize = 0;
    for token in tokens {
        if token.kind != TokenKind::Whitespace {
            if *(&source_code[ptr..ptr+token.len].trim().is_empty()) {
                let _ = append_to_file(&format!("{:?}\n", token.kind));
            }
            else {
                let _ = append_to_file(&format!("{:?}|{}\n", token.kind, &source_code[ptr..ptr+token.len]));
            }
            
        }
        
        ptr = ptr + token.len
    }
    Ok(())
}
