use serde::{Serialize, Deserialize};
use serde_json::json;
use std::io;

#[derive(Serialize, Deserialize)]
struct Note {
    todo: String,
    finished: bool, 
    due_date: String,
    date_created: String,
}

fn make_note() -> Result<()> {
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
        date_created: //TIME(FIND SOME CRATE)
    }
}
