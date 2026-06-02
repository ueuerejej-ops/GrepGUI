use std::collections::btree_map::Entry;
use std::fmt::Error;
use std::fs::DirEntry;
use std::io;
use std::env;
use std::fs;
use std::path;
use std::path::Component::ParentDir;
use std::path::Path;
use std::path::PathBuf;
use std::fs::File;
use std::io::prelude::*;
use std::io::{BufRead, BufReader};

pub struct SearchResult{
  pub line: usize,
  pub column: usize,
    
}
pub fn grep(file_path: &PathBuf,find_txt: String)->Result<SearchResult,String>{


                    if let Ok(file) = File::open(&file_path){
                        let reader = BufReader::new(file);
                       for (line_num,line)  in reader.lines().enumerate(){
                        if let Ok(text_line) = line{
                     if let Some(column_index)  = text_line.find(&find_txt){
                     
              return Ok(SearchResult {
                        line: line_num + 1,
                        column: column_index + 1,
                    });
                     }

                       }

                    }
}
Err(format!("cannot findn {}", find_txt))

}


// fn main(){
//     let file_path = Path::new( &"src/hello.txt");


//   let res =   grep(file_path, "hello".to_string());

//   if let Ok(res) = res{
//     println!("{}    {}",res.line,res.column)
//   }
// }