// I need to firstly make a make-note function. This would need to take a user input from a flag. 
// It could work with note make.
// I could match an input from a user with a match input {} statement. 
// I could make a json struct that holds notes. 
// I need serde json. 
// I need std::io::File, std::io::Write.
mod make_note;

fn main() {
    make_note::write_to_file();
}
