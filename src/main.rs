use std::fs;
use std::io;

// Opgave 3: propagering med ?
// Ide: læs en fil og returner indholdet. Hvis noget fejler, send fejlen videre med ?
fn read_file_to_string(filename: &str) -> Result<String, io::Error> {
    let content = fs::read_to_string(filename)?; // hvis fejl -> return Err(...) automatisk
    Ok(content)
}

fn main() {
    // Kald med en fil der findes og en der ikke findes
    let files = ["fil.txt", "findes_ikke.txt"];

    for filename in files {
        match read_file_to_string(filename) {
            Ok(text) => {
                println!("læste fil '{filename}'");
                println!("indhold:\n{text}");
            }
            Err(err) => {
                println!("kunne ikke læse fil '{filename}'");
                println!("fejl: {err}");
            }
        }
        println!("---");
    }
}
