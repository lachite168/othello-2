#[derive(Debug, Clone, PartialEq)]
enum Color {
    Empty,
    Black,
    White,
}

impl Color {
    fn opposed(&self) -> Self {
        match self {
            Color::Empty => Color::Empty,
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }

    fn oppose(&mut self) {
        *self = self.opposed();
    }
}

mod board {
    pub const WIDTH: i32 = 8;
    pub const HEIGHT: i32 = 8;
}

#[derive(Debug, Clone, PartialEq)]
struct Board {
    now_turn: Color,
    now_index: i32,
    black_board: u64,
    white_board: u64,
}

impl Board {
    // 0-indexed
    fn crd_to_bit(x: i32, y: i32) -> u64 {
        if !(0 <= x && x < board::WIDTH && 0 <= y && y < board::HEIGHT) {
            panic!("({}, {}) is out of the board.", x, y);
        }        
        let mut mask: u64 = 0x8000000000000000;
        mask >>= x;
        mask >>= y * 8;
        mask
    }

    fn new(set: Option<(u64, u64)>) -> Self {
        let (set_black, set_white) = match set {
            None => (0x0000000810000000, 0x0000001008000000),
            Some((b, w)) => (b, w),
        };
        Board {
            now_turn: Color::Black,
            now_index: 1,
            // for standerd setting
            black_board: set_black,
            white_board: set_white,
        }
    }

    // (player_board, opponent_board)
    fn turn_board(&self) -> (u64, u64) {
        match self.now_turn {
            Color::Empty => panic!("now_turn is Empty"),
            Color::Black => (self.black_board, self.white_board),
            Color::White => (self.white_board, self.black_board),
        }
    }

    // (player_board, opponent_board)
    fn assign_turn_board(&mut self, turn_board: (u64, u64)) {
        match self.now_turn {
            Color::Empty => panic!("now_turn is Empty"),
            Color::Black => {
                self.black_board = turn_board.0;
                self.white_board = turn_board.1;
            },
            Color::White => {
                self.black_board = turn_board.1;
                self.white_board = turn_board.0;
            },
        }
    }

    fn legal_board(&self) -> u64 {
        let (player_board, opponent_board) = self.turn_board();
        let horizontal_watch_board = opponent_board & 0x7e7e7e7e7e7e7e7e;
        let vertical_watch_board = opponent_board & 0x00ffffffffffff00;
        let all_side_watch_board = opponent_board & 0x007e7e7e7e7e7e00;
        let blank_board = !(player_board | opponent_board);
        let mut legal_board = 0;

        // left
        let mut tmp_board = horizontal_watch_board & (player_board << 1);
        for _ in 0..5 {
            tmp_board |= horizontal_watch_board & (tmp_board << 1);
        }
        legal_board = blank_board & (tmp_board << 1);

        // right
        let mut tmp_board = horizontal_watch_board & (player_board >> 1);
        for _ in 0..5 {
            tmp_board |= horizontal_watch_board & (tmp_board >> 1);
        }
        legal_board |= blank_board & (tmp_board >> 1);
        
        // down
        let mut tmp_board = vertical_watch_board & (player_board >> 8);
        for _ in 0..5 {
            tmp_board |= vertical_watch_board & (tmp_board >> 8);
        }
        legal_board |= blank_board & (tmp_board >> 8);

        // up
        let mut tmp_board = vertical_watch_board & (player_board << 8);
        for _ in 0..5 {
            tmp_board |= vertical_watch_board & (tmp_board << 8);
        }
        legal_board |= blank_board & (tmp_board << 8);

        // up-right
        let mut tmp_board = all_side_watch_board & (player_board << 7);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board << 7);
        }
        legal_board |= blank_board & (tmp_board << 7);

        // up-left
        let mut tmp_board = all_side_watch_board & (player_board << 9);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board << 9);
        }
        legal_board |= blank_board & (tmp_board << 9);

        // up-right
        let mut tmp_board = all_side_watch_board & (player_board >> 7);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board >> 7);
        }
        legal_board |= blank_board & (tmp_board >> 7);

        // up-left
        let mut tmp_board = all_side_watch_board & (player_board >> 9);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board >> 9);
        }
        legal_board |= blank_board & (tmp_board >> 9);

        legal_board
    }

    fn can_put(&self, put: u64) -> bool {
        (put & self.legal_board()) == put
    }

    // direct = 0 or 1 or ... or 7
    fn transfer(put: u64, direct: i32) -> u64 {
        match direct {
            0 => (put << 8) & 0xffffffffffffff00,
            1 => (put << 7) & 0x7f7f7f7f7f7f7f00,
            2 => (put >> 1) & 0x7f7f7f7f7f7f7f7f,
            3 => (put >> 9) & 0x007f7f7f7f7f7f7f,
            4 => (put >> 8) & 0x00ffffffffffffff,
            5 => (put >> 7) & 0x00fefefefefefefe,
            6 => (put << 1) & 0xfefefefefefefefe,
            7 => (put << 9) & 0xfefefefefefefe00,
            _ => panic!("direct (now: {}) must be 0 <= direct < 8", direct),
        }
    }

    fn reverse(&mut self, put: u64) {
        let mut turn_board = self.turn_board();
        let mut rev = 0;
        for direct in 0..8 {
            let mut rev_ = 0;
            let mut mask = Board::transfer(put, direct);
            while mask != 0 && (mask & self.turn_board().1) != 0 {
                rev_ |= mask;
                mask = Board::transfer(mask, direct);
            }
            if (mask & self.turn_board().0) != 0{
                rev |= rev_;
            }
        }
        turn_board.0 ^= put | rev;
        turn_board.1 ^= rev;
        self.now_index += 1;
        self.assign_turn_board(turn_board);
    }

    fn is_pass(&self) -> bool {
        let player_legal_board = self.legal_board();
        let mut tmp_board = self.clone();
        tmp_board.now_turn.oppose();
        let opponent_legal_board = tmp_board.legal_board();
        player_legal_board == 0x0000000000000000 && opponent_legal_board != 0x0000000000000000
    }

    fn is_game_over(&self) -> bool {
        let player_legal_board = self.legal_board();
        let mut tmp_board = self.clone();
        tmp_board.now_turn.oppose();
        let opponent_legal_board = tmp_board.legal_board();
        player_legal_board == 0x0000000000000000 && opponent_legal_board == 0x0000000000000000
    }

    // (black, white)
    fn get_result(&self) -> (i32, i32) {
        (self.black_board.count_ones() as i32, self.white_board.count_ones() as i32)
    }

    fn print(&self) {
        print!("  ");
        for v in 0..board::WIDTH {
            print!("{}  ", v);
        }
        println!("");
        let mut mask: u64 = 0x8000000000000000;
        for h in 0..board::HEIGHT {
            print!("{} ", h);
            for v in 0..board::WIDTH {
                match (self.black_board & mask, self.white_board & mask) {
                    (0, 0) => print!(" ' "),
                    (1, 0) => print!("x' "),
                    (0, 1) => print!("o' "),
                    _ => panic!("Bit Board is wrong."),
                }
                mask >>= 1;
            }
            println!("");
        }
        let (black, white) = self.get_result();
        println!("Black: x = {} --- White: o = {}", black, white);
        println!("");
    }

    // fn evaluate(&self, me )
}

fn main() {}
