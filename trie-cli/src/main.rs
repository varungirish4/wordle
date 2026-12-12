use std::io::{self, Write};
use trie::Trie;

const HELP: &str = "Commands:
  add <word>                  add one word
  find <word>                 check if a word is in the trie
  delete <word>               delete one word
  deletelist <w1> <w2> ...    delete several words (separated by spaces)
  load <file>                 load a file with one word per line
  loadlist <file>             load a file with words separated by commas/spaces
  check <file>                show which words in a file are / are not in the trie
  help                        show this list
  quit                        exit";

fn main() {
    let mut trie = Trie::new();
    println!("Word trie.");
    println!("{}", HELP);

    loop {
        print!("# ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        let bytes = io::stdin().read_line(&mut line).unwrap();
        if bytes == 0 {
            break;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let command = parts[0].to_ascii_lowercase();

        if command == "quit" {
            println!("Exited the program! Thank you!");
            break;
        }
        if command == "help" {
            println!("{}", HELP);
            continue;
        }
        if parts.len() < 2 {
            println!("Missing argument. Type 'help' for the syntax.");
            continue;
        }
        if command != "deletelist" && parts.len() > 2 {
            println!("'{}' takes exactly one argument. Type 'help' for the syntax.", command);
            continue;
        }

        let arg = parts[1];

        match command.as_str() {
            "add" => {
                if trie.contains(arg) {
                    println!("Already in the trie");
                } else if trie.insert(arg) {
                    println!("Added {}", arg);
                } else {
                    println!("Invalid word (use letters A-Z only)");
                }
            }
            "find" => {
                if trie.contains(arg) {
                    println!("Yes, {} is in the trie", arg);
                } else {
                    println!("No, {} is not in the trie", arg);
                }
            }
            "delete" => {
                if trie.delete(arg) {
                    println!("Deleted {}", arg);
                } else {
                    println!("{} is not in the trie", arg);
                }
            }
            "deletelist" => {
                let (deleted, not_found) = trie.delete_words(&parts[1..]);
                println!("Deleted ({}): {:?}", deleted.len(), deleted);
                println!("Not in the trie ({}): {:?}", not_found.len(), not_found);
            },
            "load" => match trie.load_from_lines(arg) {
                Ok(count) => println!("Added {} words", count),
                Err(e) => println!("Error: {}", e),
            },
            "loadlist" => match trie.load_from_list(arg) {
                Ok(count) => println!("Added {} words", count),
                Err(e) => println!("Error: {}", e),
            },
            "check" => {
                match trie.words_in_file(arg) {
                    Ok(words) => println!("In the trie: {:?}", words),
                    Err(e) => println!("Error: {}", e),
                }
                match trie.words_not_in_file(arg) {
                    Ok(words) => println!("Not in the trie: {:?}", words),
                    Err(e) => println!("Error: {}", e),
                }
            }
            _ => println!("Unknown command. Type 'help' for the list."),
        }
    }
}