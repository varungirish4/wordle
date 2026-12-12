//! The game logic of Wordle, with no printing and no drawing.
//!
//! Both the text version (`wordle-cli`) and the window version (`wordle-gui`)
//! use this crate, so the rules are written only once, here.

use std::fs; // lets us read the word list file
use std::io; // gives us io::Result, the error type of reading a file
use trie::Trie; // our trie data structure, used to check that a guess is a real word

/// How many letters every word in the game has.
pub const WORD_LENGTH: usize = 5;

/// How many guesses the player gets before they lose.
pub const MAX_GUESSES: usize = 6;

/// What the game tells the player about one letter of a guess.
///
/// `Clone` and `Copy` let us pass a `Feedback` around like a number.
/// `Debug` lets `assert_eq!` print it in tests, `PartialEq` lets us compare two of them with `==`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feedback {
    /// The letter is in the answer and in the right place (green).
    Correct,
    /// The letter is in the answer, but in a different place (yellow).
    Present,
    /// The letter is not in the answer, or all its copies are already used up (gray).
    Absent,
}

/// The reasons a guess can be refused.
#[derive(Debug, PartialEq)]
pub enum GuessError {
    /// The guess does not have exactly `WORD_LENGTH` letters.
    WrongLength,
    /// The guess is not a word in the trie.
    NotAWord,
    /// The game has already been won or lost, so no more guesses are allowed.
    GameOver,
}

impl GuessError {
    /// Returns a sentence we can show to the player for this error.
    pub fn message(&self) -> &str {
        // picks the sentence that matches the kind of error
        match self {
            GuessError::WrongLength => "Type a word with exactly 5 letters.",
            GuessError::NotAWord => "That word is not in the word list.",
            GuessError::GameOver => "The game is already over.",
        }
    }
}

/// Builds the trie and the list of answers from the text of a word file.
///
/// The text has one word per line. Only 5-letter words made of A-Z are kept.
/// The trie is used to check guesses. The list is used to pick the secret word,
/// because a trie cannot give us a random word but a list can.
pub fn build_dictionary(text: &str) -> (Trie, Vec<String>) {
    // creates an empty trie
    let mut trie = Trie::new();
    // an empty list that will hold every word we accept
    let mut words = Vec::new();
    // goes through the text one line (one word) at a time
    for line in text.lines() {
        // removes spaces around the word and makes it upper case so everything matches
        let word = line.trim().to_ascii_uppercase();
        // only keeps words of the right length; insert() returns true only if the word is A-Z
        if word.len() == WORD_LENGTH && trie.insert(&word) {
            // saves the word in our list so it can be picked as the answer
            words.push(word);
        }
    }
    // gives both back to the caller
    (trie, words)
}

/// Reads a word file from disk and builds the trie and the list of answers from it.
///
/// Returns an error (for example if the file does not exist) instead of crashing,
/// so the program that calls this can show a friendly message.
pub fn load_dictionary(path: &str) -> io::Result<(Trie, Vec<String>)> {
    // reads the whole file into one string; the ? returns the error early if it fails
    let text = fs::read_to_string(path)?;
    // builds the trie and the list from that text
    Ok(build_dictionary(&text))
}

/// Picks one word from the list to be the secret answer.
///
/// The caller gives us a random number (each program makes it its own way:
/// the terminal version uses the `rand` crate, the window version uses macroquad's).
/// The `%` (remainder) keeps the number inside the list, so any number works.
/// The list must not be empty, or this will panic (dividing by zero).
pub fn pick_answer(words: &[String], random_number: usize) -> &str {
    // the remainder after dividing by the length is always a valid position (0 .. length-1)
    let position = random_number % words.len();
    // gives back the word at that position
    &words[position]
}

/// Compares a guess with the answer and says what each letter of the guess is.
///
/// Both words must be `WORD_LENGTH` letters long and in upper case.
/// It works in two passes so repeated letters are handled correctly:
/// first the greens, then the yellows (which may only use answer letters that are still free).
pub fn score_guess(guess: &str, answer: &str) -> Vec<Feedback> {
    // turns the guess into a list of letters so we can use positions like guess[0]
    let guess: Vec<char> = guess.chars().collect();
    // same for the answer
    let answer: Vec<char> = answer.chars().collect();
    // starts every letter as Absent; we change the ones that match
    let mut result = vec![Feedback::Absent; WORD_LENGTH];
    // remembers which answer letters are already matched, so a letter is never used twice
    let mut used = vec![false; WORD_LENGTH];

    // PASS 1: find the letters that are in the correct place (green)
    for i in 0..WORD_LENGTH {
        // same letter at the same position?
        if guess[i] == answer[i] {
            // mark it Correct
            result[i] = Feedback::Correct;
            // this answer letter is now taken
            used[i] = true;
        }
    }

    // PASS 2: find the letters that are in the answer but in the wrong place (yellow)
    for i in 0..WORD_LENGTH {
        // skips letters that are already Correct
        if result[i] == Feedback::Correct {
            continue;
        }
        // looks through the whole answer for a matching letter that is not used yet
        for j in 0..WORD_LENGTH {
            if !used[j] && guess[i] == answer[j] {
                // mark it Present
                result[i] = Feedback::Present;
                // this answer letter is now taken
                used[j] = true;
                // stop looking: one guess letter uses only one answer letter
                break;
            }
        }
    }

    // gives the result back
    result
}

/// Turns an optional `Feedback` into a number, so we can tell which one is "stronger".
/// Nothing < Absent < Present < Correct.
fn strength(feedback: Option<Feedback>) -> u8 {
    // picks a number for each case
    match feedback {
        None => 0,
        Some(Feedback::Absent) => 1,
        Some(Feedback::Present) => 2,
        Some(Feedback::Correct) => 3,
    }
}

/// One game of Wordle: the secret word plus every guess made so far.
pub struct Game {
    /// The secret word (upper case).
    answer: String,
    /// Every accepted guess, in order (upper case).
    guesses: Vec<String>,
    /// The feedback for each guess; `results[n]` belongs to `guesses[n]`.
    results: Vec<Vec<Feedback>>,
}

impl Game {
    /// Starts a new game with the given secret word.
    pub fn new(answer: &str) -> Game {
        Game {
            // stores the answer in upper case so it matches the guesses
            answer: answer.to_ascii_uppercase(),
            // no guesses yet
            guesses: Vec::new(),
            // so no feedback yet either
            results: Vec::new(),
        }
    }

    /// The secret word. Show it to the player only when the game is over!
    pub fn answer(&self) -> &str {
        &self.answer
    }

    /// Every accepted guess so far.
    pub fn guesses(&self) -> &Vec<String> {
        &self.guesses
    }

    /// The feedback for every guess so far (same order as `guesses`).
    pub fn results(&self) -> &Vec<Vec<Feedback>> {
        &self.results
    }

    /// Tries to add a guess to the game.
    ///
    /// A guess is refused (and not counted) if the game is over, if it does not have
    /// 5 letters, or if the trie does not contain it. Upper or lower case both work.
    pub fn submit_guess(&mut self, guess: &str, trie: &Trie) -> Result<(), GuessError> {
        // no more guesses once the game has ended
        if self.is_over() {
            return Err(GuessError::GameOver);
        }
        // makes the guess upper case, because the trie stores upper case words
        let guess = guess.to_ascii_uppercase();
        // checks the length first
        if guess.len() != WORD_LENGTH {
            return Err(GuessError::WrongLength);
        }
        // asks the trie if this is a real word
        if !trie.contains(&guess) {
            return Err(GuessError::NotAWord);
        }
        // works out the colours for this guess
        let result = score_guess(&guess, &self.answer);
        // saves the guess and its colours
        self.guesses.push(guess);
        self.results.push(result);
        // everything went fine
        Ok(())
    }

    /// True if the last guess was the secret word.
    pub fn is_won(&self) -> bool {
        // looks at the last guess (there may be none yet) and compares it with the answer
        match self.guesses.last() {
            Some(last) => *last == self.answer,
            None => false,
        }
    }

    /// True if the player used all their guesses without finding the word.
    pub fn is_lost(&self) -> bool {
        !self.is_won() && self.guesses.len() >= MAX_GUESSES
    }

    /// True if the game has ended, either by winning or by losing.
    pub fn is_over(&self) -> bool {
        self.is_won() || self.is_lost()
    }

    /// The best thing we know about a letter from all guesses so far.
    ///
    /// Returns `None` if the letter was never guessed. Used to colour the on-screen keyboard.
    pub fn letter_status(&self, letter: char) -> Option<Feedback> {
        // uses every guess made so far
        self.letter_status_up_to(letter, self.guesses.len())
    }

    /// Like `letter_status`, but only looks at the first `guess_count` guesses.
    ///
    /// The window version uses this to keep the keyboard colours of the newest guess
    /// hidden until its tiles have finished flipping over.
    pub fn letter_status_up_to(&self, letter: char, guess_count: usize) -> Option<Feedback> {
        // starts with "we know nothing about this letter"
        let mut best = None;
        // goes through the first `guess_count` guesses together with their feedback
        for (guess, result) in self.guesses.iter().zip(self.results.iter()).take(guess_count) {
            // goes through every letter of that guess together with its feedback
            for (g, f) in guess.chars().zip(result.iter()) {
                // only cares about the letter we were asked about
                // and keeps the feedback only if it is stronger than what we had
                if g == letter && strength(Some(*f)) > strength(best) {
                    best = Some(*f);
                }
            }
        }
        // gives back the best feedback we found
        best
    }
}

#[cfg(test)]
mod tests {
    // brings everything from the code above into the tests
    use super::*;

    /// Turns a short text like "GY-" into feedback, so the tests are easy to read.
    /// G = Correct (green), Y = Present (yellow), anything else = Absent (gray).
    fn pattern(text: &str) -> Vec<Feedback> {
        // looks at each character and picks the matching feedback
        text.chars()
            .map(|c| match c {
                'G' => Feedback::Correct,
                'Y' => Feedback::Present,
                _ => Feedback::Absent,
            })
            .collect()
    }

    /// A small word list used by the game tests.
    fn test_trie() -> Trie {
        // builds a trie from a few words (no file needed)
        let (trie, _words) = build_dictionary("crane\nslate\nabout\nhouse\nwater\nstone\nplant\n");
        trie
    }

    #[test]
    fn score_all_correct() {
        // the exact word gives all green
        assert_eq!(score_guess("CRANE", "CRANE"), pattern("GGGGG"));
    }

    #[test]
    fn score_all_absent() {
        // no shared letters gives all gray
        assert_eq!(score_guess("BLIMP", "CRANE"), pattern("-----"));
    }

    #[test]
    fn score_wrong_places_are_yellow() {
        // every letter is in CRANE, but only the last E is in the right place
        assert_eq!(score_guess("NACRE", "CRANE"), pattern("YYYYG"));
    }

    #[test]
    fn score_repeated_letter_in_guess() {
        // CRANE has one E, so only one E in the guess may be coloured (the green one)
        assert_eq!(score_guess("EERIE", "CRANE"), pattern("--Y-G"));
    }

    #[test]
    fn score_repeated_letter_gets_only_one_yellow() {
        // ABIDE has one E, so only the first E of SPEED is yellow
        assert_eq!(score_guess("SPEED", "ABIDE"), pattern("--Y-Y"));
    }

    #[test]
    fn dictionary_keeps_only_valid_words() {
        // lower case, spaces, a blank line, wrong lengths and a digit
        let (trie, words) = build_dictionary("crane\n  SLATE  \n\nabc\ntoolong\nab1de\n");
        // only CRANE and SLATE survive, in upper case
        assert_eq!(words, vec!["CRANE", "SLATE"]);
        // the trie knows the kept words and not the rejected ones
        assert!(trie.contains("CRANE"));
        assert!(trie.contains("SLATE"));
        assert!(!trie.contains("ABC"));
    }

    #[test]
    fn load_dictionary_reads_a_file() {
        // writes a tiny word file into the temporary folder of the computer
        let path = std::env::temp_dir().join("wordle_test_words.txt");
        std::fs::write(&path, "crane\nslate\n").unwrap();
        // loads it back with our function
        let (trie, words) = load_dictionary(path.to_str().unwrap()).unwrap();
        // checks we got both words
        assert_eq!(words.len(), 2);
        assert!(trie.contains("CRANE"));
        // cleans up the temporary file
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_dictionary_missing_file_is_an_error() {
        // a file that does not exist gives an Err, not a crash
        assert!(load_dictionary("this_file_does_not_exist.txt").is_err());
    }

    #[test]
    fn pick_answer_uses_the_number_as_a_position() {
        // a list of three words
        let words = vec!["CRANE".to_string(), "SLATE".to_string(), "ABOUT".to_string()];
        // numbers 0, 1, 2 pick the words at those positions
        assert_eq!(pick_answer(&words, 0), "CRANE");
        assert_eq!(pick_answer(&words, 1), "SLATE");
        assert_eq!(pick_answer(&words, 2), "ABOUT");
    }

    #[test]
    fn pick_answer_wraps_around_big_numbers() {
        // a list of three words
        let words = vec!["CRANE".to_string(), "SLATE".to_string(), "ABOUT".to_string()];
        // 3 is one past the end, so it wraps back to the start; 1000 % 3 is 1
        assert_eq!(pick_answer(&words, 3), "CRANE");
        assert_eq!(pick_answer(&words, 1000), "SLATE");
    }

    #[test]
    fn valid_guess_is_accepted_in_any_case() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        // a lower case guess is accepted and stored in upper case
        assert_eq!(game.submit_guess("slate", &trie), Ok(()));
        assert_eq!(game.guesses().len(), 1);
        assert_eq!(game.guesses()[0], "SLATE");
        // SLATE vs CRANE: only the A and the E are in the right place
        assert_eq!(game.results()[0], pattern("--G-G"));
    }

    #[test]
    fn bad_guesses_are_refused_and_not_counted() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        // too short and too long
        assert_eq!(game.submit_guess("abc", &trie), Err(GuessError::WrongLength));
        assert_eq!(game.submit_guess("toolong", &trie), Err(GuessError::WrongLength));
        // right length but not a word in the trie
        assert_eq!(game.submit_guess("zzzzz", &trie), Err(GuessError::NotAWord));
        // none of them used up a guess
        assert_eq!(game.guesses().len(), 0);
    }

    #[test]
    fn guessing_the_answer_wins() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        // a wrong guess first: not over yet
        game.submit_guess("slate", &trie).unwrap();
        assert!(!game.is_over());
        // then the right one
        game.submit_guess("crane", &trie).unwrap();
        assert!(game.is_won());
        assert!(!game.is_lost());
        assert!(game.is_over());
    }

    #[test]
    fn six_wrong_guesses_lose() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        // six different wrong words
        for word in ["slate", "about", "house", "water", "stone", "plant"] {
            game.submit_guess(word, &trie).unwrap();
        }
        assert!(game.is_lost());
        assert!(!game.is_won());
        // the game refuses a seventh guess
        assert_eq!(game.submit_guess("crane", &trie), Err(GuessError::GameOver));
    }

    #[test]
    fn letter_status_up_to_ignores_later_guesses() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        game.submit_guess("slate", &trie).unwrap();
        game.submit_guess("water", &trie).unwrap();
        // R only appears in the second guess (WATER), so after one guess it is unknown
        assert_eq!(game.letter_status_up_to('R', 1), None);
        // after both guesses it is Present
        assert_eq!(game.letter_status_up_to('R', 2), Some(Feedback::Present));
        // counting zero guesses knows nothing at all
        assert_eq!(game.letter_status_up_to('A', 0), None);
        // letter_status is the same as looking at all the guesses
        assert_eq!(game.letter_status('R'), game.letter_status_up_to('R', 2));
    }

    #[test]
    fn letter_status_remembers_the_best_feedback() {
        let trie = test_trie();
        let mut game = Game::new("CRANE");
        game.submit_guess("slate", &trie).unwrap();
        // A and E were green, S was gray, Z was never used
        assert_eq!(game.letter_status('A'), Some(Feedback::Correct));
        assert_eq!(game.letter_status('S'), Some(Feedback::Absent));
        assert_eq!(game.letter_status('Z'), None);
        // WATER vs CRANE: the A moves from green (SLATE) to yellow, but green stays the best
        game.submit_guess("water", &trie).unwrap();
        assert_eq!(game.letter_status('A'), Some(Feedback::Correct));
        // R was yellow in WATER, so it is now known as Present
        assert_eq!(game.letter_status('R'), Some(Feedback::Present));
    }
}
