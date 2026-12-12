use macroquad::prelude::*; // everything we need for windows, drawing, colours and keyboard input
use std::f32::consts::PI; // the number pi, used by sin() to make smooth up-and-down movements
use wordle::{Feedback, Game, MAX_GUESSES, WORD_LENGTH, build_dictionary, pick_answer};

/// The whole word list, copied INTO the program when it is compiled (include_str!).
///
/// A web page cannot read files from the computer, so instead of opening
/// dictionary.txt while running, we pack its text inside the program itself.
/// The path is relative to this file: src/main.rs -> ../../dictionary.txt
const DICTIONARY_TEXT: &str = include_str!("../../dictionary.txt");

// ---------- sizes (in pixels) ----------

/// Width of the window.
const WINDOW_W: f32 = 500.0;
/// Height of the window.
const WINDOW_H: f32 = 720.0;
/// Width and height of one letter tile.
const TILE: f32 = 60.0;
/// Empty space between two tiles.
const GAP: f32 = 8.0;
/// Y position of the top of the grid.
const GRID_TOP: f32 = 70.0;
/// Y position of the message line (errors, win and lose text).
const MESSAGE_Y: f32 = 505.0;
/// Y position of the top of the on-screen keyboard.
const KEYBOARD_TOP: f32 = 530.0;
/// Width of one key of the on-screen keyboard.
const KEY_W: f32 = 38.0;
/// Height of one key of the on-screen keyboard.
const KEY_H: f32 = 46.0;
/// Empty space between two keys.
const KEY_GAP: f32 = 6.0;

// ---------- colours (red, green, blue, alpha; each from 0.0 to 1.0) ----------

/// Background of the window.
const BACKGROUND: Color = Color::new(0.07, 0.07, 0.08, 1.0);
/// Tile / key colour for a letter in the right place.
const GREEN: Color = Color::new(0.33, 0.55, 0.31, 1.0);
/// Tile / key colour for a letter in the wrong place.
const YELLOW: Color = Color::new(0.71, 0.62, 0.23, 1.0);
/// Tile / key colour for a letter that is not in the word.
const GRAY: Color = Color::new(0.23, 0.23, 0.25, 1.0);
/// Key colour for a letter that has not been guessed yet.
const KEY_UNUSED: Color = Color::new(0.51, 0.51, 0.53, 1.0);
/// Border colour of an empty tile.
const OUTLINE: Color = Color::new(0.32, 0.32, 0.34, 1.0);
/// Border colour of a tile the player has typed a letter into.
const OUTLINE_TYPED: Color = Color::new(0.55, 0.55, 0.57, 1.0);

/// Width of the wide keys (ENTER and DEL) of the on-screen keyboard.
const WIDE_KEY_W: f32 = 58.0;

/// Something the player can do: type a letter, send the word, or delete a letter.
///
/// It can come from the real keyboard or from tapping a key on the screen,
/// and the rest of the program treats both the same way.
#[derive(Clone, Copy, PartialEq)]
enum KeyAction {
    /// Add this letter to the word being typed.
    Letter(char),
    /// Send the typed word to the game (or start a new game when the game is over).
    Enter,
    /// Remove the last typed letter.
    Backspace,
}

/// One key of the on-screen keyboard: what it does, the text on it, and where it is.
struct ScreenKey {
    /// What happens when this key is pressed.
    action: KeyAction,
    /// The text drawn on the key.
    label: String,
    /// Left edge of the key.
    x: f32,
    /// Top edge of the key.
    y: f32,
    /// Width of the key (all keys have the height KEY_H).
    w: f32,
}

// ---------- animation settings (times are in seconds) ----------

/// How long one tile takes to flip over (down to a thin line and back up).
const FLIP_TIME: f32 = 0.5;
/// The delay between one tile starting to flip and the next tile starting.
const FLIP_STAGGER: f32 = 0.25;
/// The time from the first tile starting to flip until the last tile has landed.
const REVEAL_TIME: f32 = FLIP_TIME + (WORD_LENGTH - 1) as f32 * FLIP_STAGGER;
/// How long a tile "pops" (grows a little and shrinks back) when a letter is typed in it.
const POP_TIME: f32 = 0.12;
/// How much bigger a tile gets at the top of the pop (0.12 means 12% bigger).
const POP_SCALE: f32 = 0.12;
/// How long the row shakes after a word is refused.
const SHAKE_TIME: f32 = 0.5;
/// How far (in pixels) the row moves sideways at the start of the shake.
const SHAKE_SIZE: f32 = 8.0;
/// How long one tile takes to jump up and land again when the player wins.
const BOUNCE_TIME: f32 = 0.6;
/// The delay between one tile starting its jump and the next tile starting.
const BOUNCE_STAGGER: f32 = 0.1;
/// How high (in pixels) a tile jumps when the player wins.
const BOUNCE_HEIGHT: f32 = 22.0;

/// The words shown when the player wins; the one used depends on how many guesses it took.
const PRAISE: [&str; MAX_GUESSES] = ["Genius", "Magnificent", "Impressive", "Splendid", "Great", "Phew"];

/// Remembers WHEN each animation started, so we can work out how far along it is.
///
/// `None` means "that animation is not running".
/// The game logic knows nothing about this: animations are only about how things look.
struct Animations {
    /// When the newest guess started flipping over. It also marks when the win bounce starts.
    reveal_start: Option<f32>,
    /// When the typed row started shaking (after a refused word).
    shake_start: Option<f32>,
    /// When each tile of the typed row started popping (one entry per tile).
    pop_start: [Option<f32>; WORD_LENGTH],
}

impl Animations {
    /// Makes a set of animations where nothing is running.
    fn new() -> Animations {
        Animations {
            reveal_start: None,
            shake_start: None,
            pop_start: [None; WORD_LENGTH],
        }
    }

    /// True while the tiles of the newest guess are still flipping over.
    /// During this time the player cannot type, like in the real Wordle.
    fn is_revealing(&self, now: f32) -> bool {
        match self.reveal_start {
            Some(start) => now < start + REVEAL_TIME,
            None => false,
        }
    }
}

/// Settings for the window, read by macroquad when the program starts.
fn window_conf() -> Conf {
    Conf {
        // the text in the title bar of the window
        window_title: "Wordle".to_string(),
        // macroquad wants whole numbers here, so we convert our f32 sizes
        window_width: WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        // draws with every real pixel of sharp (retina / phone) screens, so text is not blurry
        high_dpi: true,
        // every other setting keeps its default value
        ..Default::default()
    }
}

/// Picks the colour for a letter from what the game knows about it.
/// `None` means "not guessed yet", which only happens for keyboard keys.
fn status_color(status: Option<Feedback>) -> Color {
    // one colour for each case
    match status {
        Some(Feedback::Correct) => GREEN,
        Some(Feedback::Present) => YELLOW,
        Some(Feedback::Absent) => GRAY,
        None => KEY_UNUSED,
    }
}

/// Draws some text so that its middle is at the point (`center_x`, `center_y`).
fn draw_centered_text(text: &str, center_x: f32, center_y: f32, font_size: f32, color: Color) {
    // normal text is just "scaled text" with a scale of 1 (100%) in both directions
    draw_centered_text_scaled(text, center_x, center_y, font_size, color, 1.0, 1.0);
}

/// Like `draw_centered_text`, but the text can be stretched: `scale_x` makes it wider or
/// narrower, `scale_y` makes it taller or shorter. Used while a tile is flipping or popping.
fn draw_centered_text_scaled(
    text: &str,
    center_x: f32,
    center_y: f32,
    font_size: f32,
    color: Color,
    scale_x: f32,
    scale_y: f32,
) {
    // asks macroquad how wide and tall this text will be at normal size
    let size = measure_text(text, None, font_size as u16, 1.0);
    // draw_text_ex lets us give extra settings: the size, the stretch and the colour
    draw_text_ex(
        text,
        // draw_text_ex wants the left edge and the baseline, so we shift by half the stretched size
        center_x - size.width * scale_x / 2.0,
        center_y + size.height * scale_y / 2.0,
        TextParams {
            font_size: font_size as u16,
            // the sideways stretch
            font_scale: scale_x,
            // how much taller than wide (the up-down stretch compared with the sideways one)
            font_scale_aspect: scale_y / scale_x,
            color,
            // every other setting keeps its default value
            ..Default::default()
        },
    );
}

/// Draws one tile with its middle at (`center_x`, `center_y`).
///
/// `scale_x` and `scale_y` stretch the tile (1.0 is normal size), which makes the
/// flip (the tile gets thin) and the pop (the tile gets a bit bigger) possible.
/// A tile with a `fill` colour is a solid square; without one it only has a border.
fn draw_tile(
    center_x: f32,
    center_y: f32,
    scale_x: f32,
    scale_y: f32,
    fill: Option<Color>,
    letter: Option<char>,
) {
    // a height of exactly zero can cause drawing problems, so we keep a tiny minimum
    let scale_y = scale_y.max(0.02);
    // the stretched width and height of the tile
    let width = TILE * scale_x;
    let height = TILE * scale_y;
    // the top-left corner, worked out from the middle
    let x = center_x - width / 2.0;
    let y = center_y - height / 2.0;

    // draws the tile: filled if it has a colour, otherwise just a border
    if let Some(color) = fill {
        draw_rectangle(x, y, width, height, color);
    } else if letter.is_some() {
        // a tile with a typed letter has a brighter border
        draw_rectangle_lines(x, y, width, height, 2.0, OUTLINE_TYPED);
    } else {
        // an empty tile has a dim border
        draw_rectangle_lines(x, y, width, height, 2.0, OUTLINE);
    }

    // draws the letter in the middle of the tile, stretched the same way as the tile
    if let Some(c) = letter {
        draw_centered_text_scaled(&c.to_string(), center_x, center_y, 36.0, WHITE, scale_x, scale_y);
    }
}

/// Draws the 6 x 5 grid of tiles: the guesses made, the word being typed, and empty tiles.
/// `anim` says which animations are running and `now` is the current time in seconds.
fn draw_grid(game: &Game, typing: &str, anim: &Animations, now: f32) {
    // how many guesses have been made so far
    let made = game.guesses().len();
    // goes through every row of the grid
    for row in 0..MAX_GUESSES {
        // goes through every tile of that row
        for col in 0..WORD_LENGTH {
            // the middle of this tile (the animations may move it a little)
            let mut center_x = (WINDOW_W - grid_width()) / 2.0 + col as f32 * (TILE + GAP) + TILE / 2.0;
            let mut center_y = GRID_TOP + row as f32 * (TILE + GAP) + TILE / 2.0;
            // how much the tile is stretched (1.0 = normal); the animations may change these
            let mut scale_x = 1.0;
            let mut scale_y = 1.0;

            // works out which letter (if any) and which fill colour (if any) this tile has
            let (letter, mut fill) = if row < made {
                // a finished guess: its letter, filled with the colour of its feedback
                let letter = game.guesses()[row].chars().nth(col);
                (letter, Some(status_color(Some(game.results()[row][col]))))
            } else if row == made {
                // the row being typed: the letters typed so far, with no fill colour
                (typing.chars().nth(col), None)
            } else {
                // a row for a later guess: empty
                (None, None)
            };

            // ANIMATIONS FOR THE ROW BEING TYPED
            if row == made {
                // SHAKE: the whole row moves left and right, getting weaker over time
                if let Some(start) = anim.shake_start {
                    // seconds since the shake started
                    let t = now - start;
                    if t >= 0.0 && t < SHAKE_TIME {
                        // sin() swings between -1 and 1; (1 - t/SHAKE_TIME) fades the swing out
                        center_x += (t * 45.0).sin() * SHAKE_SIZE * (1.0 - t / SHAKE_TIME);
                    }
                }
                // POP: the tile that just got a letter grows a little and shrinks back
                if let Some(start) = anim.pop_start[col] {
                    // how far along the pop is: 0.0 = just started, 1.0 = finished
                    let progress = (now - start) / POP_TIME;
                    if progress >= 0.0 && progress < 1.0 {
                        // sin() goes 0 -> 1 -> 0 as progress goes 0 -> 0.5 -> 1
                        let pop = 1.0 + POP_SCALE * (progress * PI).sin();
                        scale_x = pop;
                        scale_y = pop;
                    }
                }
            }

            // ANIMATIONS FOR THE NEWEST GUESS (the row just above the row being typed)
            if made > 0 && row == made - 1 {
                if let Some(start) = anim.reveal_start {
                    // FLIP: how far along this tile's flip is. Every tile starts a little later
                    // than the one before it. Below 0.0 = not started, 1.0 or more = finished.
                    let progress = (now - start - col as f32 * FLIP_STAGGER) / FLIP_TIME;
                    // in the first half the tile still looks like a typed tile (no colour yet)
                    if progress < 0.5 {
                        fill = None;
                    }
                    // while flipping, the height goes 1.0 -> 0.0 -> 1.0, like a card turning over
                    if progress >= 0.0 && progress < 1.0 {
                        scale_y = (2.0 * progress - 1.0).abs();
                    }
                    // BOUNCE: when the player has won, the tiles jump one after the other
                    if game.is_won() {
                        // seconds since this tile's jump should start (after the flips are done)
                        let t = now - start - REVEAL_TIME - col as f32 * BOUNCE_STAGGER;
                        if t >= 0.0 && t < BOUNCE_TIME {
                            // sin() goes 0 -> 1 -> 0, so the tile goes up and lands again
                            center_y -= BOUNCE_HEIGHT * (t / BOUNCE_TIME * PI).sin();
                        }
                    }
                }
            }

            // draws the tile with everything we worked out
            draw_tile(center_x, center_y, scale_x, scale_y, fill, letter);
        }
    }
}

/// The total width of the grid, used to centre it in the window.
fn grid_width() -> f32 {
    WORD_LENGTH as f32 * TILE + (WORD_LENGTH - 1) as f32 * GAP
}

/// Makes a row of normal letter keys from a text like "QWERTYUIOP".
/// Each item is (what the key does, the text on it, its width).
fn letter_keys(letters: &str) -> Vec<(KeyAction, String, f32)> {
    // an empty list that we add one key to for every letter
    let mut row = Vec::new();
    // goes through every letter of the text
    for letter in letters.chars() {
        // adds a normal-width key for this letter
        row.push((KeyAction::Letter(letter), letter.to_string(), KEY_W));
    }
    // gives the finished row back
    row
}

/// Works out the position of every key of the on-screen keyboard (done once, at the start).
fn build_keys() -> Vec<ScreenKey> {
    // the third row has the wide ENTER key, then the letters, then the wide DEL key
    let mut bottom_row = vec![(KeyAction::Enter, "ENTER".to_string(), WIDE_KEY_W)];
    bottom_row.extend(letter_keys("ZXCVBNM"));
    bottom_row.push((KeyAction::Backspace, "DEL".to_string(), WIDE_KEY_W));
    // the three rows of the keyboard
    let rows = [letter_keys("QWERTYUIOP"), letter_keys("ASDFGHJKL"), bottom_row];

    // the list of finished keys, with their positions
    let mut keys = Vec::new();
    // goes through the three rows
    for (row_number, row) in rows.iter().enumerate() {
        // the total width of this row: the gaps between keys, plus the width of every key
        let mut row_width = (row.len() - 1) as f32 * KEY_GAP;
        for (_, _, width) in row {
            row_width += width;
        }
        // the x position of the first key, so that the row is centred
        let mut x = (WINDOW_W - row_width) / 2.0;
        // the y position of every key of this row
        let y = KEYBOARD_TOP + row_number as f32 * (KEY_H + KEY_GAP);
        // goes through every key of the row
        for (action, label, width) in row {
            // saves the key with its position
            keys.push(ScreenKey { action: *action, label: label.clone(), x, y, w: *width });
            // the next key starts after this one and a gap
            x += width + KEY_GAP;
        }
    }
    // gives all the keys back
    keys
}

/// Finds which key (if any) is at the point (`x`, `y`), and returns what it does.
fn key_at(keys: &[ScreenKey], x: f32, y: f32) -> Option<KeyAction> {
    // checks every key
    for key in keys {
        // is the point inside this key's rectangle?
        if x >= key.x && x <= key.x + key.w && y >= key.y && y <= key.y + KEY_H {
            return Some(key.action);
        }
    }
    // the point is not on any key (for example it is in a gap)
    None
}

/// Draws the on-screen keyboard, coloured by what we know about each letter.
/// Only the first `shown_guesses` guesses are used for the colours, so the newest guess
/// can stay hidden until its tiles have finished flipping.
fn draw_keyboard(game: &Game, keys: &[ScreenKey], shown_guesses: usize) {
    // goes through every key
    for key in keys {
        // letter keys get the colour of what we know about that letter; ENTER and DEL stay plain
        let color = match key.action {
            KeyAction::Letter(letter) => status_color(game.letter_status_up_to(letter, shown_guesses)),
            _ => KEY_UNUSED,
        };
        // draws the key
        draw_rectangle(key.x, key.y, key.w, KEY_H, color);
        // long labels (ENTER, DEL) use smaller text so they fit
        let font_size = if key.label.len() > 1 { 18.0 } else { 24.0 };
        // draws the text in the middle of the key
        draw_centered_text(&key.label, key.x + key.w / 2.0, key.y + KEY_H / 2.0, font_size, WHITE);
    }
}

/// Picks a random secret word, using macroquad's own random number generator.
fn random_word(words: &[String]) -> &str {
    // a random number from 0 up to (not including) the number of words
    let random_number = rand::gen_range(0, words.len());
    // the library turns that number into a word of the list
    pick_answer(words, random_number)
}

/// Runs the window: handle the keyboard, then draw, once for every frame (about 60 times a second).
#[macroquad::main(window_conf)]
async fn main() {
    // builds the trie and the list of answers from the packed-in word list
    let (trie, words) = build_dictionary(DICTIONARY_TEXT);
    // gives the random number generator a different starting point every run (the current time)
    rand::srand(miniquad::date::now() as u64);
    // starts a game with a random secret word
    let mut game = Game::new(random_word(&words));
    // the letters the player has typed for the current guess
    let mut typing = String::new();
    // a message to show under the grid (for example "That word is not in the word list.")
    let mut message = String::new();
    // the keys of the on-screen keyboard, with their positions
    let keys = build_keys();
    // the animations that are running (none at the start)
    let mut anim = Animations::new();

    // this loop runs once per frame, until the window is closed
    loop {
        // the time in seconds since the program started (animations are measured with this)
        let now = get_time() as f32;
        // are the tiles of the newest guess still flipping? (if so, the player has to wait)
        let revealing = anim.is_revealing(now);

        // ---------- 1. collect what the player did this frame ----------
        // a list of actions, from the real keyboard and from taps on the screen
        let mut actions = Vec::new();
        // get_char_pressed gives the characters typed since the last frame, one at a time
        while let Some(c) = get_char_pressed() {
            // only letters count
            if c.is_ascii_alphabetic() {
                actions.push(KeyAction::Letter(c.to_ascii_uppercase()));
            }
        }
        // the Backspace and Enter keys
        if is_key_pressed(KeyCode::Backspace) {
            actions.push(KeyAction::Backspace);
        }
        if is_key_pressed(KeyCode::Enter) {
            actions.push(KeyAction::Enter);
        }
        // a click with the mouse, or a tap with a finger on a phone (a tap counts as a click)
        if is_mouse_button_pressed(MouseButton::Left) {
            // where the click happened, in real window pixels
            let (mouse_x, mouse_y) = mouse_position();
            // converts it to our 500 x 720 drawing space (the window may have another size)
            let x = mouse_x * WINDOW_W / screen_width();
            let y = mouse_y * WINDOW_H / screen_height();
            // if a key is there, add its action
            if let Some(action) = key_at(&keys, x, y) {
                actions.push(action);
            }
        }

        // ---------- 2. apply the actions ----------
        // while the tiles are flipping we ignore the player, so they can enjoy the reveal
        if !revealing {
            for action in actions {
                if game.is_over() {
                    // when the game is over, ENTER starts a new game
                    if action == KeyAction::Enter {
                        // a new game with a new random word
                        game = Game::new(random_word(&words));
                        // forgets the old typing, message and animations
                        typing.clear();
                        message.clear();
                        anim = Animations::new();
                    }
                } else {
                    match action {
                        // adds a letter, but only while the word is not full yet
                        KeyAction::Letter(c) => {
                            if typing.len() < WORD_LENGTH {
                                // the tile that gets this letter starts to pop (its position is
                                // the number of letters typed so far)
                                anim.pop_start[typing.len()] = Some(now);
                                typing.push(c);
                                // typing something hides the old error message
                                message.clear();
                            }
                        }
                        // removes the last typed letter
                        KeyAction::Backspace => {
                            typing.pop();
                            message.clear();
                        }
                        // sends the typed word to the game
                        KeyAction::Enter => match game.submit_guess(&typing, &trie) {
                            // the guess was accepted: the row is now filled, so start an empty one
                            Ok(()) => {
                                typing.clear();
                                message.clear();
                                // the tiles of this guess start flipping now
                                anim.reveal_start = Some(now);
                                // the old shake and pops belong to the row we just finished
                                anim.shake_start = None;
                                anim.pop_start = [None; WORD_LENGTH];
                            }
                            // the guess was refused: show the reason, shake the row,
                            // and keep the letters typed
                            Err(e) => {
                                message = e.message().to_string();
                                anim.shake_start = Some(now);
                            }
                        },
                    }
                }
            }
        }

        // ---------- 3. work out what to show under the grid ----------
        // are the tiles still flipping (this may have just changed because of a new guess)?
        let revealing = anim.is_revealing(now);
        // the game only counts as finished once the last tile has flipped
        let finished = game.is_over() && !revealing;
        // how many guesses the keyboard colours may use: the newest guess stays hidden while flipping
        let shown_guesses = if revealing {
            game.guesses().len() - 1
        } else {
            game.guesses().len()
        };
        // when the game is finished, the win / lose text replaces any error message
        let shown_message = if finished && game.is_won() {
            // picks the praise word that matches the number of guesses (1 guess = "Genius")
            format!("{}! Press ENTER to play again.", PRAISE[game.guesses().len() - 1])
        } else if finished && game.is_lost() {
            format!("The word was {}. Press ENTER to play again.", game.answer())
        } else {
            message.clone()
        };

        // ---------- 4. draw everything ----------
        // paints the whole window with the background colour
        clear_background(BACKGROUND);
        // we always draw as if the screen was WINDOW_W x WINDOW_H pixels;
        // this camera stretches that picture to fit the real window (or the web page)
        set_camera(&Camera2D::from_display_rect(Rect::new(0.0, WINDOW_H, WINDOW_W, -WINDOW_H)));
        // the title at the top
        draw_centered_text("WORDLE", WINDOW_W / 2.0, 35.0, 44.0, WHITE);
        // the grid of tiles
        draw_grid(&game, &typing, &anim, now);
        // the message under the grid
        draw_centered_text(&shown_message, WINDOW_W / 2.0, MESSAGE_Y, 24.0, WHITE);
        // the on-screen keyboard
        draw_keyboard(&game, &keys, shown_guesses);

        // shows the finished picture and waits for the next frame
        next_frame().await;
    }
}
