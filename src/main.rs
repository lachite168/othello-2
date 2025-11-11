#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    pub const EVAL: [i32; SIZE as usize] = [
        2714, 147, 69, -18, -18, 69, 147, 2714,
        147, -577, -186, -153, -153, -186, -577, 147,
        69, -186, -379, -122, -122, -379, -186, 69,
        -18, -153, -122, -169, -169, -122, -153, -18,
        -18, -153, -122, -169, -169, -122, -153, -18,
        69, -186, -379, -122, -122, -379, -186, 69,
        147, -577, -186, -153, -153, -186, -577, 147,
        2714, 147, 69, -18, -18, 69, 147, 2714,
    ];
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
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

    fn get_index(&self) -> i32 {
        let (black, white) = self.get_result();
        black + white
    }

    // from black
    fn evaluate(&self) -> i32 {
        let mut eval = 0;
        let mut mask: u64 = 0x8000000000000000;
        for i in 0..(board::SIZE as usize) {
            if mask & self.black_board != 0 {
                eval += board::EVAL[i];
            } else if mask & self.white_board != 0 {
                eval -= board::EVAL[i];
            }
            mask >>= 1;
        }
        eval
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
        println!("Evaluate... {}", self.evaluate());
        println!("");
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Game {
    now_turn: Color,
    value: i32,
    board: Board,
}

impl Game {
    fn new(set: Option<(u64, u64)>) -> Self {
        Game {
            now_turn: Color::Black,
            value: i32::MIN + 1,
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

    // 便利かもと思って作ったけど使わなかった.
    /*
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
    */

    // from now_turn
    fn get_result(&self) -> i32 {
        let (black, white) = self.board.get_result();
        match self.now_turn {
            Color::Black => black - white,
            Color::White => white - black,
            Color::Empty => panic!("now_turn is Empty."),
        }
    }

    // from now_turn
    fn evaluate(&self) -> i32 {
        match self.now_turn {
            Color::Black => self.board.evaluate(),
            Color::White => -self.board.evaluate(),
            Color::Empty => panic!("now_turn is Empty."),
        }
    }
}

mod search {
    pub const HIT_BONUS: i32 = 256000;
}

#[derive(Debug, Clone)]
struct Search {
    trans_tbl_up: fxhash::FxHashMap<Game, i32>,
    trans_tbl_low: fxhash::FxHashMap<Game, i32>,
    former_trans_tbl_up: fxhash::FxHashMap<Game, i32>,
    former_trans_tbl_low: fxhash::FxHashMap<Game, i32>,
}

impl Search {
    fn new() -> Self {
        Search {
            trans_tbl_up: fxhash::FxHashMap::default(),
            trans_tbl_low: fxhash::FxHashMap::default(),
            former_trans_tbl_up: fxhash::FxHashMap::default(),
            former_trans_tbl_low: fxhash::FxHashMap::default(),
        }
    }

    fn move_ordering(&self, game: &Game) -> i32 {
        match self.former_trans_tbl_up.get(&game) {
            Some(up) => search::HIT_BONUS - up,
            None => match self.former_trans_tbl_low.get(&game) {
                Some(low) => search::HIT_BONUS - low,
                None => -game.evaluate(),
            },
        }
    }

    // from now_turn
    fn negaalpha(&mut self, game: &Game, depth: u32, mut alpha: i32, mut beta: i32) -> i32 {
        if depth == 0 || game.board.is_game_over() {
            return game.evaluate();
        }

        let up = match self.trans_tbl_up.get(&game) {
            Some(u) => u.clone(),
            None => i32::MAX,
        };
        let low = match self.trans_tbl_low.get(&game) {
            Some(l) => l.clone(),
            None => i32::MIN + 1,
        };

        if up == low {
            return up;
        }

        alpha = alpha.max(low);
        beta = beta.min(up);

        let legal_board = game.board.legal_board(game.now_turn.clone());

        if legal_board == 0 {
            let mut next_game = game.clone();
            next_game.now_turn.oppose();
            return -self.negaalpha(&next_game, depth, -beta, -alpha);
        }

        let mut mask: u64 = 0x8000000000000000;
        let mut child_nodes = Vec::new();
        let mut max_score = i32::MIN + 1;

        for _i in 0..board::SIZE {
            let crd = mask & legal_board;
            if crd != 0 {
                let mut next_game = game.clone();
                next_game.board.reverse(crd, next_game.now_turn.clone());
                next_game.now_turn.oppose();

                next_game.value = self.move_ordering(&next_game);
                child_nodes.push(next_game);
            }
            mask >>= 1;
        }

        if child_nodes.len() > 1 {
            child_nodes.sort_by_key(|g| std::cmp::Reverse(g.value));
        }

        for node in child_nodes {
            let eval = -self.negaalpha(&node, depth - 1, -beta, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        }

        if max_score < alpha {
            self.trans_tbl_up.insert(game.clone(), max_score);
        } else {
            self.trans_tbl_up.insert(game.clone(), max_score);
            self.trans_tbl_low.insert(game.clone(), max_score);
        }

        max_score
    }

    fn negascout(&mut self, game: &Game, depth: u32, mut alpha: i32, mut beta: i32) -> i32 {
        if depth == 0 || game.board.is_game_over() {
            return game.evaluate();
        }

        let up = match self.trans_tbl_up.get(&game) {
            Some(u) => u.clone(),
            None => i32::MAX,
        };
        let low = match self.trans_tbl_low.get(&game) {
            Some(l) => l.clone(),
            None => i32::MIN + 1,
        };

        if up == low {
            return up;
        }

        alpha = alpha.max(low);
        beta = beta.min(up);

        let legal_board = game.board.legal_board(game.now_turn.clone());

        if legal_board == 0 {
            let mut next_game = game.clone();
            next_game.now_turn.oppose();
            return -self.negascout(&next_game, depth, -beta, -alpha);
        }

        let mut mask: u64 = 0x8000000000000000;
        let mut child_nodes = Vec::new();
        let mut max_score = i32::MIN + 1;

        for _i in 0..board::SIZE {
            let crd = mask & legal_board;
            if crd != 0 {
                let mut next_game = game.clone();
                next_game.board.reverse(crd, next_game.now_turn.clone());
                next_game.now_turn.oppose();

                next_game.value = self.move_ordering(&next_game);
                child_nodes.push(next_game);
            }
            mask >>= 1;
        }

        if child_nodes.len() > 1 {
            child_nodes.sort_by_key(|g| std::cmp::Reverse(g.value));
        }

        {
            let eval = -self.negascout(&child_nodes[0], depth - 1, -beta, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        };
        for node in child_nodes {
            let mut eval = -self.negaalpha(&node, depth - 1, -alpha - 1, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            if eval > alpha {
                alpha = eval;
                eval = -self.negascout(&node, depth - 1, -beta, -alpha);
                if eval >= beta {
                    if eval > 256 {
                        self.trans_tbl_low.insert(game.clone(), eval);
                    }
                    return eval;
                }
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        }
        if max_score < alpha {
            self.trans_tbl_up.insert(game.clone(), max_score);
        } else {
            self.trans_tbl_up.insert(game.clone(), max_score);
            self.trans_tbl_low.insert(game.clone(), max_score);
        }

        max_score
    }

    // from now_turn
    fn last_negaalpha(&mut self, game: &Game, depth: u32, mut alpha: i32, mut beta: i32) -> i32 {
        if depth == 0 || game.board.is_game_over() {
            return game.get_result();
        }

        let up = match self.trans_tbl_up.get(&game) {
            Some(u) => u.clone(),
            None => i32::MAX,
        };
        let low = match self.trans_tbl_low.get(&game) {
            Some(l) => l.clone(),
            None => i32::MIN + 1,
        };

        if up == low {
            return up;
        }

        alpha = alpha.max(low);
        beta = beta.min(up);

        let legal_board = game.board.legal_board(game.now_turn.clone());

        if legal_board == 0 {
            let mut next_game = game.clone();
            next_game.now_turn.oppose();
            return -self.last_negaalpha(&next_game, depth, -beta, -alpha);
        }

        let mut mask: u64 = 0x8000000000000000;
        let mut child_nodes = Vec::new();
        let mut max_score = i32::MIN + 1;

        for _i in 0..board::SIZE {
            let crd = mask & legal_board;
            if crd != 0 {
                let mut next_game = game.clone();
                next_game.board.reverse(crd, next_game.now_turn.clone());
                next_game.now_turn.oppose();

                next_game.value = self.move_ordering(&next_game);
                child_nodes.push(next_game);
            }
            mask >>= 1;
        }

        if child_nodes.len() > 1 {
            child_nodes.sort_by_key(|g| std::cmp::Reverse(g.value));
        }

        for node in child_nodes {
            let eval = -self.last_negaalpha(&node, depth - 1, -beta, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        }

        if max_score < alpha {
            self.trans_tbl_up.insert(game.clone(), max_score);
        } else {
            self.trans_tbl_up.insert(game.clone(), max_score);
            self.trans_tbl_low.insert(game.clone(), max_score);
        }

        max_score
    }

    // from now_turn
    fn last_negascout(&mut self, game: &Game, depth: u32, mut alpha: i32, mut beta: i32) -> i32 {
        if depth == 0 || game.board.is_game_over() {
            return game.get_result();
        }

        let up = match self.trans_tbl_up.get(&game) {
            Some(u) => u.clone(),
            None => i32::MAX,
        };
        let low = match self.trans_tbl_low.get(&game) {
            Some(l) => l.clone(),
            None => i32::MIN + 1,
        };

        if up == low {
            return up;
        }

        alpha = alpha.max(low);
        beta = beta.min(up);

        let legal_board = game.board.legal_board(game.now_turn.clone());

        if legal_board == 0 {
            let mut next_game = game.clone();
            next_game.now_turn.oppose();
            return -self.last_negascout(&next_game, depth, -beta, -alpha);
        }

        let mut mask: u64 = 0x8000000000000000;
        let mut child_nodes = Vec::new();
        let mut max_score = i32::MIN + 1;

        for _i in 0..board::SIZE {
            let crd = mask & legal_board;
            if crd != 0 {
                let mut next_game = game.clone();
                next_game.board.reverse(crd, next_game.now_turn.clone());
                next_game.now_turn.oppose();

                next_game.value = self.move_ordering(&next_game);
                child_nodes.push(next_game);
            }
            mask >>= 1;
        }

        if child_nodes.len() > 1 {
            child_nodes.sort_by_key(|g| std::cmp::Reverse(g.value));
        }

        {
            let eval = -self.last_negascout(&child_nodes[0], depth - 1, -beta, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        };
        for node in child_nodes {
            let mut eval = -self.last_negaalpha(&node, depth - 1, -alpha - 1, -alpha);
            if eval >= beta {
                if eval > 256 {
                    self.trans_tbl_low.insert(game.clone(), eval);
                }
                return eval;
            }
            if eval > alpha {
                alpha = eval;
                eval = -self.last_negascout(&node, depth - 1, -beta, -alpha);
                if eval >= beta {
                    if eval > 256 {
                        self.trans_tbl_low.insert(game.clone(), eval);
                    }
                    return eval;
                }
            }
            alpha = alpha.max(eval);
            max_score = max_score.max(eval);
        }
        if max_score < alpha {
            self.trans_tbl_up.insert(game.clone(), max_score);
        } else {
            self.trans_tbl_up.insert(game.clone(), max_score);
            self.trans_tbl_low.insert(game.clone(), max_score);
        }

        max_score
    }

    fn search(&mut self, game: &Game, depth: u32) -> u64 {
        self.trans_tbl_up.clear();
        self.trans_tbl_low.clear();
        self.former_trans_tbl_up.clear();
        self.former_trans_tbl_low.clear();

        let legal_board = game.board.legal_board(game.now_turn.clone());
        if legal_board == 0 {
            panic!("CPU cannot put anywhere.");
        }

        let mut mask: u64 = 0x8000000000000000;
        let mut child_nodes = Vec::new();

        for _i in 0..board::SIZE {
            let crd = mask & legal_board;
            if crd != 0 {
                let mut next_game = game.clone();
                next_game.board.reverse(crd, next_game.now_turn.clone());
                next_game.now_turn.oppose();
                child_nodes.push((next_game, crd));
            }
            mask >>= 1;
        }

        let start_depth = std::cmp::max(1, depth - 3);
        let mut alpha;
        let mut beta;
        let mut score;
        let mut best_move = 0x0000000000000000;

        if board::SIZE - game.board.get_index() > depth as i32 {

            // normal
            for search_depth in start_depth..=depth {
                alpha = i32::MIN + 1;
                beta = i32::MAX;
                if child_nodes.len() > 1 {
                    for node in child_nodes.iter_mut() {
                        let tmp_value = self.move_ordering(&node.0);
                        node.0.value = tmp_value;
                    }
                    child_nodes.sort_by_key(|g| std::cmp::Reverse(g.0.value));
                }

                {
                    score = -self.negascout(&child_nodes[0].0, search_depth - 1, -beta, -alpha);
                    alpha = score;
                    best_move = child_nodes[0].1;
                }

                for node in child_nodes.iter() {
                    score = -self.negaalpha(&node.0, search_depth - 1, -alpha - 1, -alpha);
                    if alpha < score {
                        alpha = score;
                        score = -self.negascout(&node.0, search_depth - 1, -beta, -alpha);
                        best_move = node.1;
                    }
                    alpha = alpha.max(score);
                }

                std::mem::swap(&mut self.trans_tbl_up, &mut self.former_trans_tbl_up);
                self.trans_tbl_up.clear();
                std::mem::swap(&mut self.trans_tbl_low, &mut self.former_trans_tbl_low);
                self.trans_tbl_low.clear();
            }

            if best_move == 0x0000000000000000 {
                panic!("Search failed.");
            }
        
        } else {

            // last
            for search_depth in start_depth..=depth {
                alpha = i32::MIN + 1;
                beta = i32::MAX;
                if child_nodes.len() > 1 {
                    for node in child_nodes.iter_mut() {
                        let tmp_value = self.move_ordering(&node.0);
                        node.0.value = tmp_value;
                    }
                    child_nodes.sort_by_key(|g| std::cmp::Reverse(g.0.value));
                }

                {
                    score = -self.last_negascout(&child_nodes[0].0, search_depth - 1, -beta, -alpha);
                    alpha = score;
                    best_move = child_nodes[0].1;
                }

                for node in child_nodes.iter() {
                    score = -self.last_negaalpha(&node.0, search_depth - 1, -alpha - 1, -alpha);
                    if alpha < score {
                        alpha = score;
                        score = -self.last_negascout(&node.0, search_depth - 1, -beta, -alpha);
                        best_move = node.1;
                    }
                    alpha = alpha.max(score);
                }

                std::mem::swap(&mut self.trans_tbl_up, &mut self.former_trans_tbl_up);
                self.trans_tbl_up.clear();
                std::mem::swap(&mut self.trans_tbl_low, &mut self.former_trans_tbl_low);
                self.trans_tbl_low.clear();
            }

            if best_move == 0x0000000000000000 {
                panic!("Search failed.");
            }

        }

        best_move
    }
}

fn read_buffer() -> Result<Vec<i32>, Box<dyn std::error::Error>> {
    let mut buffer = String::new();
    std::io::stdin().read_line(&mut buffer)?;

    let mut ret = Vec::new();
    for e in buffer.trim().split_whitespace() {
        let num: i32 = e.parse()?;
        ret.push(num);
    }

    Ok(ret)
}

fn main() {
    let mut search = Search::new();
    let mut game = Game::new(None);
    let search_depth = 11;

    println!("PvC (Player: Black) to 1, PvC (Player: White) to 2, CvC to 3");
    let mut player_input = Vec::new();
    loop {
        player_input = match read_buffer() {
            Ok(a) => a,
            Err(_) => {
                println!("Failed to parse.");
                continue;
            }
        };
        if player_input.len() != 1 {
            println!("Input ONE numbers. (not {})", player_input.len());
            continue;
        }
        if !(1 <= player_input[0] && player_input[0] <= 3) {
            println!("Input 1 or 2 or 3");
            continue;
        } else {
            break;
        }
    }

    if player_input[0] == 1 {
        // PvC (Player Black)
        game.board.print();
        while !game.board.is_game_over() {
            if game.now_turn == Color::Black {
                // player turn
                println!("You (Black: x) > ");
                let player_input = match read_buffer() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Failed to parse.");
                        continue;
                    }
                };
                if player_input.len() != 2 {
                    println!("Input TWO numbers. (not {})", player_input.len());
                    continue;
                }
                if !(0 <= player_input[0]
                    && player_input[0] < board::WIDTH
                    && 0 <= player_input[0]
                    && player_input[1] < board::HEIGHT)
                {
                    println!(
                        "({}, {}) is out of the board",
                        player_input[0], player_input[1]
                    );
                    continue;
                }
                let crd = Board::crd_to_bit(player_input[0], player_input[1]);
                if !game.board.can_put(crd, game.now_turn) {
                    println!(
                        "You cannot put at ({}, {})",
                        player_input[0], player_input[1]
                    );
                    continue;
                }
                game.put_crd(crd);
                game.board.print();
            } else if game.now_turn.clone() == Color::White {
                // CPU turn
                let crd = search.search(&game, search_depth);
                game.put_crd(crd);
                println!("CPU (White: o) > ");
                let (x, y) = Board::bit_to_crd(crd)[0];
                println!("{} {}", x, y);
                game.board.print();
            }
        }
        let (black, white) = game.board.get_result();
        if black > white {
            println!("You Win!");
        } else if black == white {
            println!("Draw...");
        } else if black < white {
            println!("You lose...");
        }

    } else if player_input[0] == 2 {
        // PvC (Player White)
        game.board.print();
        while !game.board.is_game_over() {
            if game.now_turn == Color::Black {
                // CPU turn
                let crd = search.search(&game, search_depth);
                game.put_crd(crd);
                println!("CPU (Black: x) > ");
                let (x, y) = Board::bit_to_crd(crd)[0];
                println!("{} {}", x, y);
                game.board.print();
            } else if game.now_turn.clone() == Color::White {
                // player turn
                println!("You (White: o) > ");
                let player_input = match read_buffer() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Failed to parse.");
                        continue;
                    }
                };
                if player_input.len() != 2 {
                    println!("Input TWO numbers. (not {})", player_input.len());
                    continue;
                }
                if !(0 <= player_input[0]
                    && player_input[0] < board::WIDTH
                    && 0 <= player_input[0]
                    && player_input[1] < board::HEIGHT)
                {
                    println!(
                        "({}, {}) is out of the board",
                        player_input[0], player_input[1]
                    );
                    continue;
                }
                let crd = Board::crd_to_bit(player_input[0], player_input[1]);
                if !game.board.can_put(crd, game.now_turn) {
                    println!(
                        "You cannot put at ({}, {})",
                        player_input[0], player_input[1]
                    );
                    continue;
                }
                game.put_crd(crd);
                game.board.print();
            }
        }
        let (black, white) = game.board.get_result();
        if white > black {
            println!("You Win!");
        } else if black == white {
            println!("Draw...");
        } else if black < white {
            println!("You lose...");
        }

    } else if player_input[0] == 3 {
        // CvC
        game.board.print();
        while !game.board.is_game_over() {
            let crd = search.search(&game, search_depth);
            game.put_crd(crd);
            if game.now_turn == Color::Black {
                println!("CPU (Black: x) > ");
            } else if game.now_turn == Color::White {
                println!("CPU (White: o) > ");
            }
            let (x, y) = Board::bit_to_crd(crd)[0];
            println!("{} {}", x, y);
            game.board.print();
        }
    }
}
