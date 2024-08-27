use rustc_lexer::{Token, TokenKind};
//use walkdir::{WalkDir, DirEntry};
//use std::{ffi::OsStr, fs::{File, OpenOptions}, io::{self, Read}};
use std::io::{self,Read};
use std::fs;

//use std::io::prelude::*;
use clap::Parser;



#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Filename to tokenize. Use <stdin> if not provided
    file: Option<String>,

    /// Output token position
    #[arg(short, long, default_value_t = false)]
    position: bool,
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

fn prefix_until_space(s: String) -> String {
    if let Some(index) = s.find(' ') {
        s[..index].to_string()  // Return the substring up to the first space
    } else {
        s  // Return the whole string if no space is found
    }
}

fn convert_file(source_code: String, with_line_numbers: bool) -> std::io::Result<()> {

    let tokens: Vec<Token> = rustc_lexer::tokenize(&source_code).collect();
    
    let mut ptr: usize = 0;
    let mut line: usize = 1;
    let mut col: usize = 1;
    for token in tokens {
        let val = &source_code[ptr..ptr+token.len];
        // deal with LineComment, BlockComment , Literal and Lifetime
        if token.kind != TokenKind::Whitespace {
            let token_st : String = prefix_until_space(format!("{:?}", token.kind));
            if with_line_numbers {
                println!("{}:{}|{}|{}" , line, col, token_st, val);                
            } else {
                println!("{}|{}" , token_st, val);                
            }
        }

        (line,col) = process_string(val, line, col);
        
        ptr = ptr + token.len
    }
    Ok(())
}

fn main() -> io::Result<()> {

    let args = Cli::parse();

    let source :String = if let Some(file_path) = args.file {
        // Read from the specified file
        // TODO needs to check if file exists
        let content = fs::read_to_string(file_path)?;
        content
    } else {
        // Read from standard input
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    };

    let _ = convert_file(source, args.position);
    Ok(())
}
