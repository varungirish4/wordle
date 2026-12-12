use std::fs;
use std::io;

const ALPHABET_SIZE: usize = 26;

// Node of the trie
struct TrieNode {
    children: [Option<Box<TrieNode>>; ALPHABET_SIZE],
    is_word: bool,
}

// creates an empty Node
impl TrieNode {
    fn new() -> Self {
        TrieNode {
            children: std::array::from_fn(|_| None),
            is_word: false,
        }
    }

    fn has_children(&self) -> bool {
        for child in &self.children {
            if child.is_some() {
                return true;
            }
        }
        false
    }
}

// the Trie
pub struct Trie {
    root: TrieNode,
}

// Converts a word to upper case for insertion or querying
pub fn to_upper(word: &str) -> String {
    word.to_ascii_uppercase()
}

// converts the letters to their respective indices
fn index_of(c: char) -> Option<usize> {
    if c.is_ascii_uppercase() {
        Some(c as usize - 'A' as usize)
    } else {
        None
    }
}

// Un-marks the word below `node`, and returns true if `node` is now useless.
fn set_as_none(node: &mut TrieNode, indices: &[usize]) -> bool {
    if indices.is_empty() {
        node.is_word = false;
    } else {
        let i = indices[0];
        let child = node.children[i].as_mut().unwrap();
        if set_as_none(child, &indices[1..]) {
            node.children[i] = None;
        }
    }
    !node.is_word && !node.has_children()
}

// Splits text into words - separated by commas or whitespace
fn split_words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    for word in text.split(|c: char| c == ',' || c.is_whitespace()) {
        if !word.is_empty() {
            words.push(word);
        }
    }
    words
}


// Collects valid words from the trie using only allowed letters.
fn collect_words(
    node: &TrieNode,
    prefix: &mut String,
    allowed: &[char],
    required: char,
    min_len: usize,
    results: &mut Vec<String>,
) {
    if node.is_word && prefix.len() >= min_len && prefix.contains(required) {
        results.push(prefix.clone());
    }
    for &letter in allowed {
        let i = match index_of(letter) {
            Some(i) => i,
            None => continue, // not A-Z, so there is no branch for it
        };
        if let Some(child) = &node.children[i] {
            prefix.push(letter);
            collect_words(child, prefix, allowed, required, min_len, results);
            prefix.pop(); // step back up before trying the next letter
        }
    }
}

impl Trie {
    // Creates an empty trie.
    pub fn new() -> Self {
        Trie { root: TrieNode::new() }
    }

    // Adds a word to the trie.
    // if the word is not 'A...Z' then returns false and does not add anything
    pub fn insert(&mut self, target: &str) -> bool {
        let word = to_upper(target);
        if word.is_empty() || word.chars().all(|c| index_of(c).is_some()) == false {
            return false;
        }
        let mut node = &mut self.root;
        for c in word.chars() {
            let i = index_of(c).unwrap();
            if node.children[i].is_none() {
                node.children[i] = Some(Box::new(TrieNode::new()));
            }
            node = node.children[i].as_mut().unwrap();
        }
        node.is_word = true;
        true
    }

    // Returns true if the targeted word is in the trie
    pub fn contains(&self, target: &str) -> bool {
        let word = to_upper(target);
        let mut node = &self.root;
        for c in word.chars() {
            let i = match index_of(c) {
                Some(i) => i,
                None => return false,   // not A-Z, so it can't be in the trie
            };
            match &node.children[i] {
                Some(child) => node = child,
                None => return false,   // no branch for this letter
            }
        }
        node.is_word
    }

    // Removes a word (case-insensitive), freeing unused nodes
    // Returns true if the word was present
    pub fn delete(&mut self, word: &str) -> bool {
        if !self.contains(word) {
            return false;
        }
        let word = to_upper(word);
        let mut indices = Vec::new();
        for c in word.chars() {
            indices.push(index_of(c).unwrap());
        }
        set_as_none(&mut self.root, &indices);
        true
    }

        // Loads a file with one word per line. Returns how many words were added
    pub fn load_from_lines(&mut self, path: &str) -> io::Result<usize> {
        let text = fs::read_to_string(path)?;
        let mut count = 0;
        for line in text.lines() {
            if self.insert(line.trim()) {
                count += 1;
            }
        }
        Ok(count)
    }

    // Loads a file of words separated by commas and/or whitespace and returns how many words were added
    pub fn load_from_list(&mut self, path: &str) -> io::Result<usize> {
        let text = fs::read_to_string(path)?;
        let words = split_words(&text);
        let mut count = 0;
        for word in words {
            if self.insert(word) {
                count += 1;
            }
        }
        Ok(count)
    }

    // Deletes each word in the list and returns two lists: the words that were deleted, and the words that were not in the trie
    pub fn delete_words(&mut self, words: &[&str]) -> (Vec<String>, Vec<String>) {
        let mut deleted = Vec::new();
        let mut not_found = Vec::new();
        for word in words {
            if self.delete(word) {
                deleted.push(word.to_string());
            } else {
                not_found.push(word.to_string());
            }
        }
        (deleted, not_found)
    }

    // Returns the words in the file that are in the trie
    pub fn words_in_file(&self, path: &str) -> io::Result<Vec<String>> {
        let text = fs::read_to_string(path)?;
        let mut found = Vec::new();
        for word in split_words(&text) {
            if self.contains(&word) {
                found.push(word.to_string());
            }
        }
        Ok(found)
    }

    // Returns the words in the file that are not in the trie
    pub fn words_not_in_file(&self, path: &str) -> io::Result<Vec<String>> {
        let text = fs::read_to_string(path)?;
        let mut missing = Vec::new();
        for word in split_words(&text) {
            if !self.contains(&word) {
                missing.push(word.to_string());
            }
        }
        Ok(missing)
    }

    // Returns alphabetically sorted words using only allowed letters
    // containing the required letter and meeting the minimum length
    pub fn words_using(&self, allowed: &[char], required: char, min_len: usize) -> Vec<String> {
        let mut results = Vec::new();
        let mut prefix = String::new();
        collect_words(&self.root, &mut prefix, allowed, required, min_len, &mut results);
        results.sort();
        results
    }

    #[cfg(test)]
    fn node_count(&self) -> usize {
        count_nodes(&self.root)
    }

}

#[cfg(test)]
fn count_nodes(node: &TrieNode) -> usize {
    let mut total = 1; // this node itself
    for child in &node.children {
        if let Some(c) = child {
            total += count_nodes(c);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    // Checks that an empty trie contains no words
    #[test]
    fn empty_trie_contains_nothing() {
        let t = Trie::new();
        assert!(!t.contains("CAT"));
        assert!(!t.contains(""));
    }

    // Checks that an inserted word can be found
    #[test]
    fn insert_then_find() {
        let mut t = Trie::new();
        assert!(t.insert("CAT"));
        assert!(t.contains("CAT"));
    }

    // Checks that a prefix of a word is not treated as a complete word
    #[test]
    fn prefix_is_not_a_word() {
        let mut t = Trie::new();
        t.insert("CAR");
        assert!(!t.contains("CA"));
    }

    // Checks that a word and its longer extension can both exist
    #[test]
    fn word_and_its_extension_both_found() {
        let mut t = Trie::new();
        t.insert("CAR");
        t.insert("CARD");
        assert!(t.contains("CAR") && t.contains("CARD"));
        assert!(!t.contains("CARDS"));
    }

    // Checks that words can be inserted and found regardless of case
    #[test]
    fn lowercase_works() {
        let mut t = Trie::new();
        t.insert("dog");
        assert!(t.contains("DOG") && t.contains("dog"));
    }

    // Checks that empty words and words with invalid characters are rejected
    #[test]
    fn invalid_words_rejected() {
        let mut t = Trie::new();
        assert!(!t.insert("don't"));
        assert!(!t.insert(""));
        assert!(!t.contains("don't"));
    }

    // Checks that an existing word can be deleted
    #[test]
    fn delete_existing_word() {
        let mut t = Trie::new();
        t.insert("CAT");
        assert!(t.delete("CAT"));
        assert!(!t.contains("CAT"));
    }

    // Checks that deleting a missing word fails without affecting other words
    #[test]
    fn delete_missing_word_returns_false() {
        let mut t = Trie::new();
        t.insert("CAT");
        assert!(!t.delete("DOG"));
        assert!(t.contains("CAT"));
    }

    // Checks that a prefix that is not a complete word cannot be deleted
    #[test]
    fn delete_prefix_that_is_not_a_word() {
        let mut t = Trie::new();
        t.insert("CAR");
        assert!(!t.delete("CA"));
        assert!(t.contains("CAR"));
    }

    // Checks that deleting a shorter word keeps its longer extension
    #[test]
    fn delete_word_keeps_its_extension() {
        let mut t = Trie::new();
        t.insert("CAR");
        t.insert("CARD");
        assert!(t.delete("CAR"));
        assert!(!t.contains("CAR"));
        assert!(t.contains("CARD"));
    }

    // Checks that deleting a longer word keeps its shorter word
    #[test]
    fn delete_extension_keeps_the_shorter_word() {
        let mut t = Trie::new();
        t.insert("CAR");
        t.insert("CARD");
        assert!(t.delete("CARD"));
        assert!(t.contains("CAR"));
        assert!(!t.contains("CARD"));
    }

    // Checks that deleting the same word twice fails the second time
    #[test]
    fn delete_twice_second_returns_false() {
        let mut t = Trie::new();
        t.insert("CAT");
        assert!(t.delete("CAT"));
        assert!(!t.delete("CAT"));
    }

    // Checks that deleting a word in the middle of a chain preserves the other words and removes unused nodes
    #[test]
    fn delete_middle_of_a_chain() {
        let mut t = Trie::new();
        t.insert("A");
        t.insert("AB");
        t.insert("ABC");
        assert!(t.delete("AB"));
        assert!(t.contains("A") && t.contains("ABC"));
        assert!(!t.contains("AB"));
        assert_eq!(t.node_count(), 4); // path to ABC must stay
        assert!(t.delete("ABC"));
        assert!(t.contains("A"));
        assert_eq!(t.node_count(), 2); // root, A
    }

    // Checks that deletion handles lowercase, empty and invalid words correctly
    #[test]
    fn delete_handles_lowercase_empty_and_invalid() {
        let mut t = Trie::new();
        t.insert("dog");
        assert!(t.delete("DOG"));
        assert!(!t.delete(""));
        assert!(!t.delete("don't"));
    }

    // Checks that deleting a word removes its entire unused chain of nodes
    #[test]
    fn set_as_none_removes_whole_dead_chain() {
        let mut t = Trie::new();
        t.insert("CARD");
        assert_eq!(t.node_count(), 5); // root, C, A, R, D
        assert!(t.delete("CARD"));
        assert_eq!(t.node_count(), 1); // only the root remains
    }

    // Checks that deleting a longer word preserves nodes needed by a shorter word
    #[test]
    fn set_as_none_stops_at_shorter_word() {
        let mut t = Trie::new();
        t.insert("CAR");
        t.insert("CARD");
        t.delete("CARD");
        assert_eq!(t.node_count(), 4); // root, C, A, R
        assert!(t.contains("CAR"));
    }

    // Checks that deleting one word preserves the nodes shared with another word
    #[test]
    fn set_as_none_stops_at_shared_prefix() {
        let mut t = Trie::new();
        t.insert("CAT");
        t.insert("CAR");
        t.delete("CAT");
        assert_eq!(t.node_count(), 4); // root, C, A, R
        assert!(t.contains("CAR"));
    }

    // Checks that deleting a word with an extension does not remove any required nodes
    #[test]
    fn deleting_inner_word_removes_nothing() {
        let mut t = Trie::new();
        t.insert("CAR");
        t.insert("CARD");
        t.delete("CAR");
        assert_eq!(t.node_count(), 5); // CARD still needs the whole path
        assert!(t.contains("CARD"));
    }

    // Checks that unsuccessful deletions do not remove any nodes
    #[test]
    fn failed_delete_removes_nothing() {
        let mut t = Trie::new();
        t.insert("CARD");
        assert!(!t.delete("CAR"));
        assert!(!t.delete("CARDS"));
        assert_eq!(t.node_count(), 5);
    }

    // Creates a temporary file containing the given text for file-related tests
    fn temp_file(name: &str, contents: &str) -> String {
        let path = std::env::temp_dir().join(format!("trie_test_{name}.txt"));
        std::fs::write(&path, contents).unwrap();
        path.to_string_lossy().into_owned()
    }

    // Checks that words are loaded correctly from a file with one word per line
    #[test]
    fn load_one_word_per_line() {
        let p = temp_file("lines", "cat\ncar\n\ncard\n");
        let mut t = Trie::new();
        assert_eq!(t.load_from_lines(&p).unwrap(), 3);
        assert!(t.contains("CAR") && t.contains("CARD"));
    }

    // Checks that words separated by commas and whitespace are loaded correctly
    #[test]
    fn load_comma_and_space_separated() {
        let p = temp_file("list", "cat, car  dog,\nfish");
        let mut t = Trie::new();
        assert_eq!(t.load_from_list(&p).unwrap(), 4);
        assert!(t.contains("FISH"));
    }

    // Checks that loading a file that does not exist returns an error
    #[test]
    fn load_missing_file_is_an_error() {
        let mut t = Trie::new();
        assert!(t.load_from_lines("no_such_file.txt").is_err());
    }

    // Checks that deleting a list separates deleted words from words not found
    #[test]
    fn delete_a_list_of_words() {
        let mut t = Trie::new();
        t.insert("CAT");
        t.insert("DOG");
        let (deleted, not_found) = t.delete_words(&["CAT", "DOG", "FISH"]);
        assert_eq!(deleted, vec!["CAT", "DOG"]);
        assert_eq!(not_found, vec!["FISH"]);
        assert_eq!(t.node_count(), 1);
    }

    // Checks that a file's words are correctly divided into those in and not in the trie
    #[test]
    fn words_in_and_not_in() {
        let p = temp_file("guess", "cat, dog, fish");
        let mut t = Trie::new();
        t.insert("CAT");
        t.insert("FISH");
        assert_eq!(t.words_in_file(&p).unwrap(), vec!["cat", "fish"]);
        assert_eq!(t.words_not_in_file(&p).unwrap(), vec!["dog"]);
    }

    use rand::rngs::StdRng;
    use rand::seq::SliceRandom;
    use rand::{Rng, SeedableRng};

    // Makes a random word of 1 to 10 letters A-Z
    fn random_word(rng: &mut StdRng) -> String {
        let length = rng.gen_range(1..=10);
        let mut word = String::new();
        for _ in 0..length {
            let letter = (b'A' + rng.gen_range(0..26)) as char;
            word.push(letter);
        }
        word
    }

    // Makes n different random words
    fn random_words(rng: &mut StdRng, n: usize) -> Vec<String> {
        let mut words = Vec::new();
        for _ in 0..n {
            words.push(random_word(rng));
        }
        words.sort();
        words.dedup(); // remove duplicates
        words
    }

    // Checks that many random words can all be inserted, found and deleted correctly
    #[test]
    fn random_insert_find_delete_all() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut words = random_words(&mut rng, 5000);
        let mut t = Trie::new();

        for w in &words {
            assert!(t.insert(w), "could not insert {}", w);
        }
        for w in &words {
            assert!(t.contains(w), "missing {}", w);
        }

        words.shuffle(&mut rng); // delete in a different order
        for w in &words {
            assert!(t.delete(w), "could not delete {}", w);
            assert!(!t.contains(w), "{} still found after delete", w);
        }
        assert_eq!(t.node_count(), 1); // only the root is left
    }

    // Checks that deleting half of many random words preserves all remaining words
    #[test]
    fn random_delete_half_keeps_the_other_half() {
        let mut rng = StdRng::seed_from_u64(7);
        let mut words = random_words(&mut rng, 5000);
        words.shuffle(&mut rng);
        let half = words.len() / 2;

        let mut t = Trie::new();
        for w in &words {
            t.insert(w);
        }
        for w in &words[..half] {
            t.delete(w);
        }
        for w in &words[..half] {
            assert!(!t.contains(w), "{} should be gone", w);
        }
        for w in &words[half..] {
            assert!(t.contains(w), "{} should still be there", w);
        }
    }

    // Checks that random guesses are correctly divided into words found and not found in the trie
    #[test]
    fn random_guesses_split_into_in_and_not_in() {
        let mut rng = StdRng::seed_from_u64(99);
        let dictionary = random_words(&mut rng, 2000);
        let guesses = random_words(&mut rng, 2000);

        let mut t = Trie::new();
        for w in &dictionary {
            t.insert(w);
        }

        let path = temp_file("random_guesses", &guesses.join(", "));
        let found = t.words_in_file(&path).unwrap();
        let missing = t.words_not_in_file(&path).unwrap();

        // every guess lands in exactly one of the two lists
        assert_eq!(found.len() + missing.len(), guesses.len());
        for w in &found {
            assert!(dictionary.contains(w), "{} wrongly reported as found", w);
        }
        for w in &missing {
            assert!(!dictionary.contains(w), "{} wrongly reported as missing", w);
        }
    }

    // Checks that words_using keeps only words made from the allowed letters
    // that contain the required letter and are long enough
    #[test]
    fn words_using_filters_by_letters_required_and_length() {
        let mut t = Trie::new();
        for w in ["AROMATIC", "COMIC", "TACIT", "ATOM", "CAT", "COMICS", "ACTOR"] {
            t.insert(w);
        }
        let letters = ['C', 'A', 'I', 'M', 'O', 'R', 'T'];
        // ATOM has no C, CAT is too short, COMICS uses S
        assert_eq!(
            t.words_using(&letters, 'C', 4),
            vec!["ACTOR", "AROMATIC", "COMIC", "TACIT"]
        );
        assert_eq!(t.words_using(&letters, 'C', 6), vec!["AROMATIC"]);
    }

    // Checks that words_using handles an empty trie and a required letter nothing uses
    #[test]
    fn words_using_empty_cases() {
        let t = Trie::new();
        assert!(t.words_using(&['A', 'B'], 'A', 1).is_empty());
        let mut t2 = Trie::new();
        t2.insert("CAT");
        assert!(t2.words_using(&['C', 'A', 'T'], 'Z', 1).is_empty());
    }

    // Checks that words_using agrees with checking every word one by one
    #[test]
    fn words_using_matches_brute_force() {
        let mut rng = StdRng::seed_from_u64(5);
        let words = random_words(&mut rng, 3000);
        let mut t = Trie::new();
        for w in &words {
            t.insert(w);
        }
        let letters = ['E', 'A', 'R', 'T', 'S', 'N', 'L'];
        let mut expected = Vec::new();
        for w in &words {
            if w.len() >= 3 && w.contains('E') && w.chars().all(|c| letters.contains(&c)) {
                expected.push(w.clone());
            }
        }
        assert_eq!(t.words_using(&letters, 'E', 3), expected);
    }
}