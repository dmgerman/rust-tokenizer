use rustc_lexer::{Token, TokenKind};
//use walkdir::{WalkDir, DirEntry};
//use std::{ffi::OsStr, fs::{File, OpenOptions}, io::{self, Read}};
use std::fs::File;
use std::io::Read;
//use std::io::prelude::*;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The file argument (required)
    file: String,

    /// The optional line number argument
    #[arg(short, long, default_value_t = false)]
    line: bool,
}



fn process_string(s: &str, mut line_count: usize, mut char_count: usize) -> (usize, usize) {
    for c in s.chars() {
        if c == '\n' {
            line_count += 1;
            char_count = 1; // Reset character count for a new line
        } else {
            char_count += 1;
        }
    }
    (line_count, char_count)
}

fn prefix_until_space(s: &str) -> &str {
    if let Some(index) = s.find(' ') {
        &s[..index]  // Return the substring up to the first space
    } else {
        s  // Return the whole string if no space is found
    }
}

fn convert_file(file_path: String, with_line_numbers: bool) -> std::io::Result<()> {
    // Read the source code from the file
    
    // TODO needs to check if file exists

    let mut file = File::open(file_path)?;

    let mut source_code = String::new();

    file.read_to_string(&mut source_code)?;

    let tokens: Vec<Token> = rustc_lexer::tokenize(&source_code).collect();

    
    let mut ptr: usize = 0;
    let mut line: usize = 1;
    let mut col: usize = 1;
    for token in tokens {
        let val = &source_code[ptr..ptr+token.len];
        // deal with LineComment, BlockComment , Literal and Lifetime

        if token.kind != TokenKind::Whitespace {

            if with_line_numbers {
                println!("{}:{}|{:?}|{}" , line, col, token.kind, val);                
            } else {
                println!("{:?}|{}" , token.kind, val);                
            }
        }
        

        (line,col) = process_string(val, line, col);
        
        ptr = ptr + token.len
    }
    Ok(())
}

fn main() {
    //    walk_rust_files("/mnt/c/Users/abahrani/cregitDBExtract/rustParse")
    let args = Cli::parse();


    let _ = convert_file(args.file, args.line);
}
