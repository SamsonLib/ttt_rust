use std::fmt;
use std::io::{self, Write};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Cell {
    X,
    O,
    Empty,
}

impl Cell {
    fn opponent(self) -> Self {
        match self {
            Cell::X => Cell::O,
            Cell::O => Cell::X,
            Cell::Empty => unreachable!(),
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cell::X => write!(f, "\x1b[31mX\x1b[0m"),
            Cell::O => write!(f, "\x1b[34mO\x1b[0m"),
            Cell::Empty => write!(f, "\x1b[90m·\x1b[0m"),
        }
    }
}

#[derive(Clone, Copy)]
struct Board([Cell; 9]);

const WINS: [[usize; 3]; 8] = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8],
    [0, 3, 6], [1, 4, 7], [2, 5, 8],
    [0, 4, 8], [2, 4, 6],
];

impl Board {
    fn new() -> Self {
        Self([Cell::Empty; 9])
    }

    fn set(&mut self, idx: usize, player: Cell) -> Result<(), &'static str> {
        match self.0.get(idx) {
            None => Err("Cell out of bounds"),
            Some(Cell::Empty) => { self.0[idx] = player; Ok(()) }
            Some(_) => Err("Cell already taken"),
        }
    }

    fn winner(&self) -> Option<Cell> {
        WINS.iter().find_map(|&[a, b, c]| {
            (self.0[a] != Cell::Empty && self.0[a] == self.0[b] && self.0[b] == self.0[c])
                .then_some(self.0[a])
        })
    }

    fn is_full(&self) -> bool {
        self.0.iter().all(|&c| c != Cell::Empty)
    }

    fn game_over(&self) -> bool {
        self.winner().is_some() || self.is_full()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in 0..3 {
            writeln!(f, "{}", if row == 0 { "╭───┬───┬───╮" } else { "├───┼───┼───┤" })?;
            for col in 0..3 {
                let idx = row * 3 + col;
                let cell = match self.0[idx] {
                    Cell::Empty => format!("\x1b[90m{}\x1b[0m", idx),
                    c => format!("{c}"),
                };
                write!(f, "│ {cell} ")?;
            }
            writeln!(f, "│")?;
        }
        writeln!(f, "╰───┴───┴───╯")
    }
}

fn minimax(board: &Board, player: Cell, maximizing: bool) -> (i32, usize) {
    if let Some(winner) = board.winner() {
        return (if winner == Cell::O { 1 } else { -1 }, 0);
    }
    if board.is_full() {
        return (0, 0);
    }

    let (mut best, cmp): (i32, fn(i32, i32) -> bool) = if maximizing {
        (i32::MIN, |a, b| a > b)
    } else {
        (i32::MAX, |a, b| a < b)
    };
    let mut best_move = 0;

    for i in 0..9 {
        if board.0[i] == Cell::Empty {
            let mut next = *board;
            next.set(i, if maximizing { Cell::O } else { Cell::X }).unwrap();
            let (score, _) = minimax(&next, player, !maximizing);
            if cmp(score, best) {
                best = score;
                best_move = i;
            }
        }
    }
    (best, best_move)
}

fn main() {
    let mut board = Board::new();
    let mut current = Cell::X;

    loop {
        println!("{board}");

        let idx = if current == Cell::X {
            print!("Player X: ");
            io::stdout().flush().unwrap();
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            match input.trim().parse::<usize>() {
                Ok(n) => n,
                Err(_) => { println!("Invalid input."); continue; }
            }
        } else {
            let (_, m) = minimax(&board, Cell::O, true);
            println!("AI plays: {m}");
            m
        };

        match board.set(idx, current) {
            Err(e) => { println!("{e}"); continue; }
            Ok(_) => {}
        }

        if board.game_over() {
            println!("{board}");
            match board.winner() {
                Some(Cell::X) => println!("X wins!"),
                Some(Cell::O) => println!("O wins!"),
                _ => println!("Draw!"),
            }
            break;
        }

        current = current.opponent();
    }
}
