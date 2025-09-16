/* 
 * In order to do this, I need to write a json attribute table set to a note file.
 * I would need to learn again how to use serde_json. I think i just use a json Serialize keyword
 * which makes a variable for me which I then write to a file. I would need to append it to the
 * file, however. let's start with creating a variable that holds the serialzed json set. 
 */
use std::error::Error;
use std::os::unix::fs::OpenOptionsExt;
use serde::{Serialize, Deserialize};
use std::io::{self};
use std::fs::{self, File};
use std::io::Write;

#[derive(Serialize, Deserialize)]
struct Note {
    todo: String,
    finished: bool, 
    due_date: String,
    date_created: String,
}

pub fn make_json() -> Result<String, Box<dyn Error>> {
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

    let json = serde_json::to_string(&note)?;
    Ok(json)
}

/*
 * In order for my code to then write to a file. I need to use std::fs::File.
 * I would like to firstly take the output of make_json() and input it to a new function called
 * write_to_file(make_json()).
 */

pub fn write_to_file() -> Result<(), Box<dyn Error>> {
    let json = make_json()?;
    let mut file = File::options().append(true).create(true).open("/home/callum/Documents/notes.json")?;
    writeln!(&mut file, "{json}")?;
    Ok(())
}
