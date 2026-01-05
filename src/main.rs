use std::{
    fmt::Display,
    io::{self, Write, stdout},
};

#[derive(Clone, Copy, Debug)]
enum SquareValue {
    Empty,
    X,
    O,
}

impl Display for SquareValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SquareValue::Empty => f.write_str(" "),
            SquareValue::X => f.write_str("X"),
            SquareValue::O => f.write_str("O"),
        }
    }
}

#[derive(Debug)]
enum PlayerTurn {
    Player1,
    Player2,
}

enum PlayerCommand {
    Quit,
    Play(usize, usize),
}

struct GameState {
    board: [[SquareValue; 3]; 3],
    player_turn: PlayerTurn,
    running: bool,
}

impl GameState {
    fn new() -> GameState {
        GameState {
            board: [[SquareValue::Empty; 3]; 3],
            player_turn: PlayerTurn::Player1,
            running: true,
        }
    }
}

// taking input
// updating board
// checking winning
// score system
fn main() {
    welcome_loop();

    let mut game_state = GameState::new();
    while (game_state.running) {
        clear_terminal();
        print_game_state(&game_state);

        let player_input = get_player_input();
        process_player_input(&player_input, &mut game_state);
    }
}

fn welcome_loop() {
    clear_terminal();
    print_help();
    println!("Press Space to start");
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        if input.chars().nth(0).unwrap() == ' ' {
            break;
        }
        input.clear();
    }
}

fn clear_terminal() {
    print!("\x1B[3J\x1B[2J\x1B[H");
    stdout().flush().unwrap();
}

fn print_help() {
    println!("--- HELP ---");
    println!("Available Commands:");
    println!("q - quit the game");
    println!("[0-2],[0-2] - place your mark");
    println!("h - print this help menu");
}

fn print_game_state(game_state: &GameState) {
    println!("Player Turn: {:?}", game_state.player_turn);
    for row in 0..3 {
        println!(
            "|{}|{}|{}|",
            game_state.board[0][row], game_state.board[1][row], game_state.board[2][row]
        );
    }
}

fn get_player_input() -> PlayerCommand {
    let mut input = String::new();
    loop {
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input line!");

        println!("Input: {}", input);
        println!("Input length: {}", input.len());

        if input.trim().len() == 1 && input.chars().nth(0).unwrap() == 'q' {
            return PlayerCommand::Quit;
        } else if input.trim().len() == 3 && input.chars().nth(1).unwrap() == ',' {
            let col = input.chars().nth(0).unwrap().to_digit(10);
            let row = input.chars().nth(2).unwrap().to_digit(10);
            match (col, row) {
                (Some(col), Some(row)) => {
                    return PlayerCommand::Play(col as usize, row as usize);
                }
                _ => (),
            }
        }
        println!("Invalid input!");
        input.clear();
    }
}

// TODO clean
fn process_player_input(player_input: &PlayerCommand, game_state: &mut GameState) {
    match player_input {
        PlayerCommand::Quit => game_state.running = false,
        PlayerCommand::Play(col, row) => {
            game_state.board[*col][*row] = match game_state.player_turn {
                PlayerTurn::Player1 => {
                    game_state.player_turn = PlayerTurn::Player2;
                    SquareValue::X
                }
                PlayerTurn::Player2 => {
                    game_state.player_turn = PlayerTurn::Player1;
                    SquareValue::O
                }
            }
        }
    }
}
