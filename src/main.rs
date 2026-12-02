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

fn advance_token(st: &str, old_line_count: usize, old_col_count: usize) -> (usize, usize) {
    // advance counter for line and column according to current token string s
    // if string contains a \n, advance line and rest column
    fn update_counts((line_count, col_count): (usize, usize), c: char) -> (usize, usize) {
        if c == '\n' {
            (line_count + 1, 1)
        } else {
            (line_count, col_count + 1)
        }
    }
    
    st.chars().fold (
        (old_line_count, old_col_count),
        update_counts
        )
}

fn name_until_space(token:TokenKind) -> String {
    let st = format!("{:?}", token);
    if let Some(index) = st.find(' ') {
        st[..index].to_string()  // Return the substring up to the first space
    } else {
        st 
    }
}

fn tokenize_string(source_code: String, with_line_numbers: bool) -> std::io::Result<()> {

    let process_token = |(offset, line, col):(usize, usize, usize),
                         token: rustc_lexer::Token| -> (usize, usize, usize) {

                             // this closure processes each token
                             // at a given offset, line and column
                             // prints it as required
                             // and advances the 3 values

        let token_string = &source_code[offset..offset+token.len];
	let clean_token_string = token_string.replace("\n", " ");

        if token.kind != TokenKind::Whitespace {
            let token_name : String = name_until_space(token.kind);
            if with_line_numbers {
                println!("{}:{}|{}|{}" , line, col, token_name, clean_token_string);                
            } else {
                println!("{}|{}" , token_name, clean_token_string);                
            }
        }
        let (n_line,n_col) = advance_token(token_string, line, col);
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

    let unit_prefix  = if args.position {
        "-:-|"
    } else {
        ""
    };
        

    println!("{}begin_unit|revision:1.0.0;language:Rust;cregit-version:0.0.a",unit_prefix);
    let _ = tokenize_string(source, args.position);

    println!("{}end_unit", unit_prefix);

    Ok(())
}
