use rand::Rng; // gives us the gen_range method for picking a random number
use std::io::{self, Write}; // io for reading the keyboard, Write for flush()
use wordle::{Feedback, Game, MAX_GUESSES, WORD_LENGTH, load_dictionary, pick_answer};

/// The file that holds the words, one word per line (the same one the other games use).
const DICTIONARY_FILE: &str = "dictionary.txt";

/// Turns the feedback of one guess into coloured squares, like "🟩⬛🟨⬛⬛".
///
/// The game logic only says Correct / Present / Absent.
/// Deciding how that looks on screen is the job of this program.
fn to_squares(result: &[Feedback]) -> String {
    // an empty text that we add one square to for every letter
    let mut squares = String::new();
    // goes through the feedback of each letter
    for feedback in result {
        // picks the square that matches the feedback and adds it to the text
        match feedback {
            Feedback::Correct => squares.push_str("🟩"),
            Feedback::Present => squares.push_str("🟨"),
            Feedback::Absent => squares.push_str("⬛"),
        }
    }
    // gives the finished text back
    squares
}

/// Asks the player to type something and returns it, or `None` if the input has ended.
fn read_line() -> Option<String> {
    // shows the prompt; print! does not add a new line
    print!("Your guess: ");
    // forces the prompt to appear now instead of waiting for a new line
    io::stdout().flush().unwrap();
    // an empty string that will hold what the player types
    let mut line = String::new();
    // takes the input of the user and stores it in `line`
    let bytes = io::stdin().read_line(&mut line).unwrap();
    // 0 bytes means the input has ended (for example Ctrl+D)
    if bytes == 0 {
        return None;
    }
    // gives back the text without the new line at the end
    Some(line.trim().to_string())
}

/// Plays one game in the terminal.
fn main() {
    // loads the trie and the list of answers; if the file is missing, say so and stop
    let (trie, words) = match load_dictionary(DICTIONARY_FILE) {
        Ok(loaded) => loaded,
        Err(e) => {
            println!("Could not read {}: {}", DICTIONARY_FILE, e);
            return;
        }
    };
    // makes sure the file had usable words, otherwise we cannot play
    if words.is_empty() {
        println!("No {}-letter words found in {}.", WORD_LENGTH, DICTIONARY_FILE);
        return;
    }

    // creates the random number generator
    let mut rng = rand::thread_rng();
    // picks a random number (the library turns it into a position in the list)
    let random_number = rng.gen_range(0..words.len());
    // starts a game with the secret word picked by that number
    let mut game = Game::new(pick_answer(&words, random_number));
    // welcome message
    println!("WORDLE - guess the {}-letter word in {} tries.", WORD_LENGTH, MAX_GUESSES);

    // keeps playing until the player wins or runs out of guesses
    while !game.is_over() {
        // shows which guess this is (guesses so far + 1)
        println!("Guess {}/{}", game.guesses().len() + 1, MAX_GUESSES);
        // gets what the player typed; if the input ended, quit the program
        let typed = match read_line() {
            Some(text) => text,
            None => return,
        };
        // gives the guess to the game, which checks it and works out the colours
        match game.submit_guess(&typed, &trie) {
            Ok(()) => {
                // the position of the guess that was just added
                let last = game.guesses().len() - 1;
                // prints its coloured squares and the word
                println!("{}  {}", to_squares(&game.results()[last]), game.guesses()[last]);
            }
            // the guess was refused: tell the player why (it did not use up a try)
            Err(e) => println!("{}", e.message()),
        }
    }

    // the loop ended, so the game is over: say how it went
    if game.is_won() {
        println!("You got it in {} tries!", game.guesses().len());
    } else {
        println!("Out of guesses! The word was {}.", game.answer());
    }
}
