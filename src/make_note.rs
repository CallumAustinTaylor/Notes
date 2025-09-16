/* 
 * In order to do this, I need to write a json attribute table set to a note file.
 * I would need to learn again how to use serde_json. I think i just use a json Serialize keyword
 * which makes a variable for me which I then write to a file. I would need to append it to the
 * file, however. let's start with creating a variable that holds the serialzed json set. 
 */
use std::error;
use serde::{Serialize, Deserialize};
use serde_json::json;
use std::io::{self, prelude::*};
use std::fs::File;

#[derive(Serialize, Deserialize)]
struct Note {
    todo: String,
    finished: bool, 
    due_date: String,
    date_created: String,
}

type Result<T> = std::result::Result<T, Box<dyn error::Error>>;

fn make_note() -> Result<String> {
    // Create a new mutable todo string for making a note json attr set.
    let mut todo = String::new();
     
    // Create a new mutable due date string for the json set. 
    let mut duedate = String::new();

    // Prompt user to make a note
    println!("What would you like to do?");
    io::stdin().read_line(&mut todo)?;
    
    // Prompt user to make a due date
    println!("When is this note due for?");
    io::stdin().read_line(&mut duedate)?;

    let note = Note {
        todo: todo,
        finished: false,
        due_date: duedate,
        date_created: String::from("Today.")//TIME(FIND SOME CRATE)
    };

    let json = serde_json::to_string(&note)?
}

/*
 * In order for my code to then write to a file. I need to use std::fs::File.
 * I would like to firstly take the output of make_note() and input it to a new function called
 * write_to_file(make_note()).
 */

fn write_to_file(make_note()) -> Result<()> {
}
