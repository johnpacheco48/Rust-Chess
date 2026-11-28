#[derive(PartialEq, Copy, Clone)]
pub enum PieceType {
    Knight,
    King,
    Queen,
    Bishop,
    Rook,
    Pawn,
    None,
}

#[derive(PartialEq, Copy, Clone)]
pub enum Color {
    Black,
    White,
    None,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Square {
    file: char,
    rank: u8,
    piece: PieceType,
    color: Color,
    has_moved: bool,
}

pub struct Board {
    a1: Square,
    a2: Square,
    a3: Square,
    a4: Square,
    a5: Square,
    a6: Square,
    a7: Square,
    a8: Square,
    b1: Square,
    b2: Square,
    b3: Square,
    b4: Square,
    b5: Square,
    b6: Square,
    b7: Square,
    b8: Square,
    c1: Square,
    c2: Square,
    c3: Square,
    c4: Square,
    c5: Square,
    c6: Square,
    c7: Square,
    c8: Square,
    d1: Square,
    d2: Square,
    d3: Square,
    d4: Square,
    d5: Square,
    d6: Square,
    d7: Square,
    d8: Square,
    e1: Square,
    e2: Square,
    e3: Square,
    e4: Square,
    e5: Square,
    e6: Square,
    e7: Square,
    e8: Square,
    f1: Square,
    f2: Square,
    f3: Square,
    f4: Square,
    f5: Square,
    f6: Square,
    f7: Square,
    f8: Square,
    g1: Square,
    g2: Square,
    g3: Square,
    g4: Square,
    g5: Square,
    g6: Square,
    g7: Square,
    g8: Square,
    h1: Square,
    h2: Square,
    h3: Square,
    h4: Square,
    h5: Square,
    h6: Square,
    h7: Square,
    h8: Square,
    i9: Square,
}

fn main() {
    let board = create_board();
    move_piece(&mut board, "a2", "a3");
}

fn get_legal_moves<'a>(board: &'a Board, square: &Square) -> Vec<&'a Square> {
    let mut legal_moves: Vec<&Square> = Vec::new();
    let mut possible_moves: Vec<&Square> = Vec::new();
    match square.piece {
        PieceType::Knight => {
            possible_moves.push(get_square(board, square.rank + 2, add_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank + 1, add_file(square.file, 2)));
            possible_moves.push(get_square(board, square.rank + 2, sub_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank + 1, sub_file(square.file, 2)));
            possible_moves.push(get_square(board, square.rank - 2, add_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank - 1, add_file(square.file, 2)));
            possible_moves.push(get_square(board, square.rank - 2, sub_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank - 1, sub_file(square.file, 2)));
        }
        PieceType::Bishop => {
            for i in 1..=8 {
                possible_moves.push(get_square(board, square.rank + i, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank + i, sub_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, sub_file(square.file, i)));
            }
        }
        PieceType::Rook => {
            for i in 1..=8 {
                possible_moves.push(get_square(board, square.rank + i, square.file));
                possible_moves.push(get_square(board, square.rank, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, square.file));
                possible_moves.push(get_square(board, square.rank, sub_file(square.file, i)));
            }
        }
        PieceType::Queen => {
            for i in 1..=8 {
                possible_moves.push(get_square(board, square.rank + i, square.file));
                possible_moves.push(get_square(board, square.rank, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, square.file));
                possible_moves.push(get_square(board, square.rank, sub_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank + i, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank + i, sub_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, add_file(square.file, i)));
                possible_moves.push(get_square(board, square.rank - i, sub_file(square.file, i)));
            }
        }
        PieceType::King => {
            possible_moves.push(get_square(board, square.rank + 1, square.file));
            possible_moves.push(get_square(board, square.rank, add_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank - 1, square.file));
            possible_moves.push(get_square(board, square.rank, sub_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank + 1, add_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank + 1, sub_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank - 1, add_file(square.file, 1)));
            possible_moves.push(get_square(board, square.rank - 1, sub_file(square.file, 1)));
        }
        PieceType::Pawn => {
            if square.has_moved == false {
                possible_moves.push(get_square(board, square.rank + 2, square.file));
            }
            possible_moves.push(get_square(board, square.rank + 1, square.file));
            if get_square(board, square.rank + 1, add_file(square.file, 1)).piece != PieceType::None
            {
                possible_moves.push(get_square(board, square.rank + 1, add_file(square.file, 1)));
            }
            if get_square(board, square.rank + 1, sub_file(square.file, 1)).piece != PieceType::None
            {
                possible_moves.push(get_square(board, square.rank + 1, sub_file(square.file, 1)));
            }
        }
        PieceType::None => (),
    }
    for p_square in possible_moves {
        if p_square.color == square.color || p_square.rank == 9 || p_square.file == 'i' {
            continue;
        }
        legal_moves.push(p_square);
    }
    return legal_moves;
}

fn get_square<'a>(board: &Board, square: &str) -> &'a Square {
    let rank = square.chars().nth(2);
    let file = square.chars().nth(1);
    match rank {
        1 => match file {
            'a' => return &board.a1,
            'b' => return &board.b1,
            'c' => return &board.c1,
            'd' => return &board.d1,
            'e' => return &board.e1,
            'f' => return &board.f1,
            'g' => return &board.g1,
            'h' => return &board.h1,
            _ => return &board.i9,
        },
        2 => match file {
            'a' => return &board.a2,
            'b' => return &board.b2,
            'c' => return &board.c2,
            'd' => return &board.d2,
            'e' => return &board.e2,
            'f' => return &board.f2,
            'g' => return &board.g2,
            'h' => return &board.h2,
            _ => return &board.i9,
        },
        3 => match file {
            'a' => return &board.a3,
            'b' => return &board.b3,
            'c' => return &board.c3,
            'd' => return &board.d3,
            'e' => return &board.e3,
            'f' => return &board.f3,
            'g' => return &board.g3,
            'h' => return &board.h3,
            _ => return &board.i9,
        },
        4 => match file {
            'a' => return &board.a4,
            'b' => return &board.b4,
            'c' => return &board.c4,
            'd' => return &board.d4,
            'e' => return &board.e4,
            'f' => return &board.f4,
            'g' => return &board.g4,
            'h' => return &board.h4,
            _ => return &board.i9,
        },
        5 => match file {
            'a' => return &board.a5,
            'b' => return &board.b5,
            'c' => return &board.c5,
            'd' => return &board.d5,
            'e' => return &board.e5,
            'f' => return &board.f5,
            'g' => return &board.g5,
            'h' => return &board.h5,
            _ => return &board.i9,
        },
        6 => match file {
            'a' => return &board.a6,
            'b' => return &board.b6,
            'c' => return &board.c6,
            'd' => return &board.d6,
            'e' => return &board.e6,
            'f' => return &board.f6,
            'g' => return &board.g6,
            'h' => return &board.h6,
            _ => return &board.i9,
        },
        7 => match file {
            'a' => return &board.a7,
            'b' => return &board.b7,
            'c' => return &board.c7,
            'd' => return &board.d7,
            'e' => return &board.e7,
            'f' => return &board.f7,
            'g' => return &board.g7,
            'h' => return &board.h7,
            _ => return &board.i9,
        },
        8 => match file {
            'a' => return &board.a8,
            'b' => return &board.b8,
            'c' => return &board.c8,
            'd' => return &board.d8,
            'e' => return &board.e8,
            'f' => return &board.f8,
            'g' => return &board.g8,
            'h' => return &board.h8,
            _ => return &board.i9,
        },
        _ => return &board.i9,
    };
}

fn move_piece(board: &mut Board, from: &str, to: &str) {
    let legal_moves = get_legal_moves(board, from);
    let mut is_legal: bool = false;
    for l_square in legal_moves {
        if l_square == to {
            is_legal = true;
        };
    }
    if is_legal == true {
        to.piece = from.piece;
        to.color = from.color;
        from.piece = PieceType::None;
        from.color = Color::None;
    }
}

fn add_file(a: char, b: u8) -> char {
    let mut value: u8;
    match a {
        'a' => value = 1,
        'b' => value = 2,
        'c' => value = 3,
        'd' => value = 4,
        'e' => value = 5,
        'f' => value = 6,
        'g' => value = 7,
        'h' => value = 8,
        _ => value = 9,
    };
    value += b;
    match value {
        1 => return 'a',
        2 => return 'b',
        3 => return 'c',
        4 => return 'd',
        5 => return 'e',
        6 => return 'f',
        7 => return 'g',
        8 => return 'h',
        _ => return 'i',
    }
}

fn sub_file(a: char, b: u8) -> char {
    let mut value: u8;
    match a {
        'a' => value = 1,
        'b' => value = 2,
        'c' => value = 3,
        'd' => value = 4,
        'e' => value = 5,
        'f' => value = 6,
        'g' => value = 7,
        'h' => value = 8,
        _ => value = 9,
    };
    value -= b;
    match value {
        1 => return 'a',
        2 => return 'b',
        3 => return 'c',
        4 => return 'd',
        5 => return 'e',
        6 => return 'f',
        7 => return 'g',
        8 => return 'h',
        _ => return 'i',
    }
}

fn create_board() -> Board {
    let board = Board {
        a1: Square {
            file: ('a'),
            rank: (1),
            piece: (PieceType::Rook),
            color: (Color::White),
            has_moved: true,
        },
        a2: Square {
            file: 'a',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        a3: Square {
            file: 'a',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        a4: Square {
            file: 'a',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        a5: Square {
            file: 'a',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        a6: Square {
            file: 'a',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        a7: Square {
            file: 'a',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        a8: Square {
            file: 'a',
            rank: 8,
            piece: PieceType::Rook,
            color: Color::Black,
            has_moved: true,
        },
        b1: Square {
            file: 'b',
            rank: 1,
            piece: PieceType::Knight,
            color: Color::White,
            has_moved: true,
        },
        b2: Square {
            file: 'b',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        b3: Square {
            file: 'b',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        b4: Square {
            file: 'b',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        b5: Square {
            file: 'b',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        b6: Square {
            file: 'b',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        b7: Square {
            file: 'b',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        b8: Square {
            file: 'b',
            rank: 8,
            piece: PieceType::Knight,
            color: Color::Black,
            has_moved: true,
        },
        c1: Square {
            file: 'c',
            rank: 1,
            piece: PieceType::Bishop,
            color: Color::White,
            has_moved: true,
        },
        c2: Square {
            file: 'c',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        c3: Square {
            file: 'c',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        c4: Square {
            file: 'c',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        c5: Square {
            file: 'c',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        c6: Square {
            file: 'c',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        c7: Square {
            file: 'c',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        c8: Square {
            file: 'c',
            rank: 8,
            piece: PieceType::Bishop,
            color: Color::Black,
            has_moved: true,
        },
        d1: Square {
            file: 'd',
            rank: 1,
            piece: PieceType::Queen,
            color: Color::White,
            has_moved: true,
        },
        d2: Square {
            file: 'd',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        d3: Square {
            file: 'd',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        d4: Square {
            file: 'd',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        d5: Square {
            file: 'd',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        d6: Square {
            file: 'd',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        d7: Square {
            file: 'd',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        d8: Square {
            file: 'd',
            rank: 8,
            piece: PieceType::Queen,
            color: Color::Black,
            has_moved: true,
        },
        e1: Square {
            file: 'e',
            rank: 1,
            piece: PieceType::King,
            color: Color::White,
            has_moved: true,
        },
        e2: Square {
            file: 'e',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        e3: Square {
            file: 'e',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        e4: Square {
            file: 'e',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        e5: Square {
            file: 'e',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        e6: Square {
            file: 'e',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        e7: Square {
            file: 'e',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        e8: Square {
            file: 'e',
            rank: 8,
            piece: PieceType::King,
            color: Color::Black,
            has_moved: true,
        },
        f1: Square {
            file: 'f',
            rank: 1,
            piece: PieceType::Bishop,
            color: Color::White,
            has_moved: true,
        },
        f2: Square {
            file: 'f',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        f3: Square {
            file: 'f',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        f4: Square {
            file: 'f',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        f5: Square {
            file: 'f',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        f6: Square {
            file: 'f',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        f7: Square {
            file: 'f',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        f8: Square {
            file: 'f',
            rank: 8,
            piece: PieceType::Bishop,
            color: Color::Black,
            has_moved: true,
        },
        g1: Square {
            file: 'g',
            rank: 1,
            piece: PieceType::Knight,
            color: Color::White,
            has_moved: true,
        },
        g2: Square {
            file: 'g',
            rank: 2,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        g3: Square {
            file: 'g',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        g4: Square {
            file: 'g',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        g5: Square {
            file: 'g',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        g6: Square {
            file: 'g',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        g7: Square {
            file: 'g',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        g8: Square {
            file: 'g',
            rank: 8,
            piece: PieceType::Knight,
            color: Color::Black,
            has_moved: true,
        },
        h1: Square {
            file: 'h',
            rank: 1,
            piece: PieceType::Rook,
            color: Color::White,
            has_moved: true,
        },
        h2: Square {
            file: 'h',
            rank: 1,
            piece: PieceType::Pawn,
            color: Color::White,
            has_moved: false,
        },
        h3: Square {
            file: 'h',
            rank: 3,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        h4: Square {
            file: 'h',
            rank: 4,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        h5: Square {
            file: 'h',
            rank: 5,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        h6: Square {
            file: 'h',
            rank: 6,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
        h7: Square {
            file: 'h',
            rank: 7,
            piece: PieceType::Pawn,
            color: Color::Black,
            has_moved: false,
        },
        h8: Square {
            file: 'h',
            rank: 3,
            piece: PieceType::Rook,
            color: Color::Black,
            has_moved: true,
        },
        i9: Square {
            file: 'i',
            rank: 9,
            piece: PieceType::None,
            color: Color::None,
            has_moved: true,
        },
    };
    return board;
}
