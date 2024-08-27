use rustc_lexer::TokenKind;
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

fn advance_token(s: &str, old_line_count: usize, old_char_count: usize) -> (usize, usize) {

    fn update_counts((line_count, char_count): (usize, usize), c: char) -> (usize, usize) {
        if c == '\n' {
            (line_count + 1, 1)
        } else {
            (line_count, char_count + 1)
        }
    }
    
    s.chars().fold (
        (old_line_count, old_char_count),
        update_counts
        )
}

fn name_until_space(token:TokenKind) -> String {
    let s = format!("{:?}", token);
    if let Some(index) = s.find(' ') {
        s[..index].to_string()  // Return the substring up to the first space
    } else {
        s  // Return the whole string if no space is found
    }
}

fn tokenize_string(source_code: String, with_line_numbers: bool) -> std::io::Result<()> {

    let process_token = |(offset, line, col):(usize, usize, usize),
                         token: rustc_lexer::Token| -> (usize, usize, usize) {

                             // this closure processes each token
                             // at a given offset, line and column
                             // prints it as required
                             // and advances the 3 values

        let val = &source_code[offset..offset+token.len];

        if token.kind != TokenKind::Whitespace {
            let token_st : String = name_until_space(token.kind);
            if with_line_numbers {
                println!("{}:{}|{}|{}" , line, col, token_st, val);                
            } else {
                println!("{}|{}" , token_st, val);                
            }
        }
        let (n_line,n_col) = advance_token(val, line, col);
        (offset + token.len, n_line, n_col)
    };

    let tokens = rustc_lexer::tokenize(&source_code);

    tokens.fold(
        (0, 1, 1),
        process_token
    );

    Ok(())
}

fn main() -> io::Result<()> {

    let args = Cli::parse();

    let source :String = if let Some(file_path) = args.file {
        let content = fs::read_to_string(file_path)?;
        content
    } else {
        // Read from standard input
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    };

    let _ = tokenize_string(source, args.position);
    Ok(())
}
