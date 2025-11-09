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
    pub const SIZE: i32 = WIDTH * HEIGHT;
}

#[derive(Debug, Clone, PartialEq)]
struct Board {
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

    // 0-indexed
    fn bit_to_crd(crd: u64) -> Vec<(i32, i32)> {
        let mut ret = Vec::new();
        let mut mask: u64 = 0x8000000000000000;
        for i in 1..=board::SIZE {
            if mask & crd != 0 {
                let x = (i - 1) % 8;
                let y = (i - 1) / 8;
                ret.push((x, y));
            }
            mask >>= 1;
        }
        ret
    }

    fn new(set: Option<(u64, u64)>) -> Self {
        // for standerd setting
        let (set_black, set_white) = match set {
            None => (0x0000000810000000, 0x0000001008000000),
            Some((b, w)) => (b, w),
        };
        Board {
            black_board: set_black,
            white_board: set_white,
        }
    }

    // (me_board, you_board)
    fn me_you_board(&self, me: Color) -> (u64, u64) {
        match me {
            Color::Black => (self.black_board, self.white_board),
            Color::White => (self.white_board, self.black_board),
            Color::Empty => panic!("me is Empty"),
        }
    }

    // (me_board, you_board)
    fn assign_me_you_board(&mut self, me_you_board: (u64, u64), me: Color) {
        match me {
            Color::Black => {
                self.black_board = me_you_board.0;
                self.white_board = me_you_board.1;
            }
            Color::White => {
                self.black_board = me_you_board.1;
                self.white_board = me_you_board.0;
            }
            Color::Empty => panic!("me is Empty"),
        }
    }

    fn legal_board(&self, me: Color) -> u64 {
        let (player_board, opponent_board) = self.me_you_board(me);
        let horizontal_watch_board = opponent_board & 0x7e7e7e7e7e7e7e7e;
        let vertical_watch_board = opponent_board & 0x00ffffffffffff00;
        let all_side_watch_board = opponent_board & 0x007e7e7e7e7e7e00;
        let blank_board = !(player_board | opponent_board);
        let mut legal_board;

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

        // down-right
        let mut tmp_board = all_side_watch_board & (player_board >> 7);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board >> 7);
        }
        legal_board |= blank_board & (tmp_board >> 7);

        // down-left
        let mut tmp_board = all_side_watch_board & (player_board >> 9);
        for _ in 0..5 {
            tmp_board |= all_side_watch_board & (tmp_board >> 9);
        }
        legal_board |= blank_board & (tmp_board >> 9);

        legal_board
    }

    fn can_put(&self, put: u64, me: Color) -> bool {
        (put & self.legal_board(me)) == put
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

    fn reverse(&mut self, put: u64, me: Color) {
        let mut turn_board = self.me_you_board(me.clone());
        let mut rev = 0;
        for direct in 0..8 {
            let mut rev_ = 0;
            let mut mask = Board::transfer(put, direct);
            while mask != 0 && (mask & turn_board.1) != 0 {
                rev_ |= mask;
                mask = Board::transfer(mask, direct);
            }
            if (mask & turn_board.0) != 0 {
                rev |= rev_;
            }
        }
        turn_board.0 ^= put | rev;
        turn_board.1 ^= rev;
        self.assign_me_you_board(turn_board, me);
    }

    fn is_pass(&self, me: Color) -> bool {
        self.legal_board(me.clone()) == 0x0000000000000000
            && self.legal_board(me.opposed()) != 0x0000000000000000
    }

    fn is_game_over(&self) -> bool {
        self.legal_board(Color::Black) == 0x0000000000000000
            && self.legal_board(Color::White) == 0x0000000000000000
    }

    // (black, white)
    fn get_result(&self) -> (i32, i32) {
        (
            self.black_board.count_ones() as i32,
            self.white_board.count_ones() as i32,
        )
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
            for _v in 0..board::WIDTH {
                match (self.black_board & mask != 0, self.white_board & mask != 0) {
                    (false, false) => print!(" ' "),
                    (true, false) => print!("x' "),
                    (false, true) => print!("o' "),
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

    // from black
    fn evaluate(&self) -> i32 {
        let (black, white) = self.get_result();
        black - white
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Game {
    now_turn: Color,
    board: Board,
}

impl Game {
    fn new(set: Option<(u64, u64)>) -> Self {
        Game {
            now_turn: Color::Black,
            board: Board::new(set),
        }
    }

    fn put_crd(&mut self, crd: u64) {
        self.board.reverse(crd, self.now_turn.clone());
        self.now_turn.oppose();

        if self.board.is_pass(self.now_turn.clone()) {
            self.now_turn.oppose();
        }
    }

    fn put(&mut self, x: i32, y: i32) {
        if !(0 <= x && x < board::WIDTH && 0 <= y && y < board::HEIGHT) {
            panic!("({}, {}) is out of the board", x, y);
        }
        let crd = Board::crd_to_bit(x, y);
        if !self.board.can_put(crd, self.now_turn.clone()) {
            panic!("cannot put at ({}, {})", x, y);
        }

        self.put_crd(crd);
    }

    // from now_turn
    fn evaluate(&self) -> i32 {
        let (black, white) = self.board.get_result();
        // from black
        let tmp_eval = black - white;
        match self.now_turn {
            Color::Black => tmp_eval,
            Color::White => -tmp_eval,
            Color::Empty => panic!("now_turn is Empty."),
        }
    }
}

// from black
fn alphabeta(game: Game, depth: usize, mut alpha: i32, mut beta: i32) -> i32 {
    if depth == 0 || game.board.is_game_over() {
        return game.board.evaluate();
    }

    let legal_board = game.board.legal_board(game.now_turn.clone());

    if legal_board == 0 {
        let mut next_game = game.clone();
        next_game.now_turn.oppose();
        return alphabeta(next_game, depth - 1, alpha, beta);
    }

    match game.now_turn {
        Color::Black => {
            let mut mask: u64 = 0x8000000000000000;
            let mut max_eval = i32::MIN;
            for _i in 0..board::SIZE {
                let crd = mask & legal_board;
                if crd != 0 {
                    let mut next_game = game.clone();
                    next_game.board.reverse(crd, next_game.now_turn.clone());
                    next_game.now_turn.oppose();

                    let tmp_eval = alphabeta(next_game, depth - 1, alpha, beta);

                    max_eval = max_eval.max(tmp_eval);
                    alpha = alpha.max(tmp_eval);
                    if alpha >= beta {
                        break;
                    }
                }
                mask >>= 1;
            }
            return max_eval;
        }
        Color::White => {
            let mut mask: u64 = 0x8000000000000000;
            let mut min_eval = i32::MAX;
            for _i in 0..board::SIZE {
                let crd = mask & legal_board;
                if crd != 0 {
                    let mut next_game = game.clone();
                    next_game.board.reverse(crd, next_game.now_turn.clone());
                    next_game.now_turn.oppose();

                    let tmp_eval = alphabeta(next_game, depth - 1, alpha, beta);

                    min_eval = min_eval.min(tmp_eval);
                    beta = beta.min(min_eval);
                    if alpha >= beta {
                        break;
                    }
                }
                mask >>= 1;
            }
            return min_eval;
        }
        Color::Empty => {
            panic!("now_turn is Empty.")
        }
    }
}

fn search(game: &Game, depth: usize) -> u64 {
    let legal_board = game.board.legal_board(game.now_turn.clone());
    if legal_board == 0 {
        panic!("CPU cannot put anywhere.");
    }

    let mut mask: u64 = 0x8000000000000000;
    let mut best_move: u64 = 0x0000000000000000;
    let mut best_eval = i32::MIN;

    for _i in 0..board::SIZE {
        let crd = mask & game.board.legal_board(game.now_turn.clone());
        if crd != 0 {
            let mut next_game = game.clone();
            next_game.board.reverse(crd, next_game.now_turn.clone());
            next_game.now_turn.oppose();

            let eval = match game.now_turn.clone() {
                Color::Black => alphabeta(next_game, depth - 1, i32::MIN, i32::MAX),
                Color::White => -alphabeta(next_game, depth - 1, i32::MIN, i32::MAX),
                Color::Empty => panic!("now_turn is Empty"),
            };
            if eval > best_eval {
                best_move = crd;
                best_eval = eval;
            }
        }
        mask >>= 1;
    }

    best_move
}

fn read_buffer() -> Result<Vec<usize>, Box<dyn std::error::Error>> {
    let mut buffer = String::new();
    std::io::stdin().read_line(&mut buffer)?;

    let mut ret = Vec::new();
    for e in buffer.trim().split_whitespace() {
        let num: usize = e.parse()?;
        ret.push(num);
    }

    Ok(ret)
}

fn main() {
    let mut game = Game::new(None);
    let search_depth = 12;

    game.board.print();
    while !game.board.is_game_over() {
        if game.board.is_pass(game.now_turn.clone()) {
            match game.now_turn {
                Color::Black => println!("CPU (Black: x) must pass."),
                Color::White => println!("CPU (White: o) must pass"),
                Color::Empty => panic!("now_turn is Empty"),
            }
            game.now_turn.oppose();
            game.board.print();
        } else if game.now_turn == Color::Black {
            let crd = search(&game, search_depth);
            game.put_crd(crd);
            println!("CPU (Black: x) > ");
            let (x, y) = Board::bit_to_crd(crd)[0];
            println!("{} {}", x, y);
            game.board.print();
        } else if game.now_turn == Color::White {
            let crd = search(&game, search_depth);
            game.put_crd(crd);
            println!("CPU (White: o) > ");
            let (x, y) = Board::bit_to_crd(crd)[0];
            println!("{} {}", x, y);
            game.board.print();
        }
    }
}
