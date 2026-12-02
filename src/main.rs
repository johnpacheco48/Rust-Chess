#[derive(PartialEq, Copy, Clone, Debug)]
pub enum PieceType {
    Nite,
    King,
    Quen,
    Bish,
    Rook,
    Pawn,
    None,
}

#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Color {
    Black,
    White,
    None,
}

#[derive(PartialEq)]
pub struct State {
    turn: Color,
    legal: bool,
    win: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Square {
    file: char,
    rank: i8,
    piece: PieceType,
    color: Color,
    has_moved: bool,
}

#[derive(Clone, Copy, Debug)]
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
use std::io;
fn main() {
    let mut board = create_board();
    let mut state = State {
        turn: Color::White,
        legal: false,
        win: false,
    };
    loop {
        if state.win == false {
            if state.turn == Color::White {
                {
                    println!("White to move");
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a8.piece),
                        format!("{:?}", board.b8.piece),
                        format!("{:?}", board.c8.piece),
                        format!("{:?}", board.d8.piece),
                        format!("{:?}", board.e8.piece),
                        format!("{:?}", board.f8.piece),
                        format!("{:?}", board.g8.piece),
                        format!("{:?}", board.h8.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a7.piece),
                        format!("{:?}", board.b7.piece),
                        format!("{:?}", board.c7.piece),
                        format!("{:?}", board.d7.piece),
                        format!("{:?}", board.e7.piece),
                        format!("{:?}", board.f7.piece),
                        format!("{:?}", board.g7.piece),
                        format!("{:?}", board.h7.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a6.piece),
                        format!("{:?}", board.b6.piece),
                        format!("{:?}", board.c6.piece),
                        format!("{:?}", board.d6.piece),
                        format!("{:?}", board.e6.piece),
                        format!("{:?}", board.f6.piece),
                        format!("{:?}", board.g6.piece),
                        format!("{:?}", board.h6.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a5.piece),
                        format!("{:?}", board.b5.piece),
                        format!("{:?}", board.c5.piece),
                        format!("{:?}", board.d5.piece),
                        format!("{:?}", board.e5.piece),
                        format!("{:?}", board.f5.piece),
                        format!("{:?}", board.g5.piece),
                        format!("{:?}", board.h5.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a4.piece),
                        format!("{:?}", board.b4.piece),
                        format!("{:?}", board.c4.piece),
                        format!("{:?}", board.d4.piece),
                        format!("{:?}", board.e4.piece),
                        format!("{:?}", board.f4.piece),
                        format!("{:?}", board.g4.piece),
                        format!("{:?}", board.h4.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a3.piece),
                        format!("{:?}", board.b3.piece),
                        format!("{:?}", board.c3.piece),
                        format!("{:?}", board.d3.piece),
                        format!("{:?}", board.e3.piece),
                        format!("{:?}", board.f3.piece),
                        format!("{:?}", board.g3.piece),
                        format!("{:?}", board.h3.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a2.piece),
                        format!("{:?}", board.b2.piece),
                        format!("{:?}", board.c2.piece),
                        format!("{:?}", board.d2.piece),
                        format!("{:?}", board.e2.piece),
                        format!("{:?}", board.f2.piece),
                        format!("{:?}", board.g2.piece),
                        format!("{:?}", board.h2.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.a1.piece),
                        format!("{:?}", board.b1.piece),
                        format!("{:?}", board.c1.piece),
                        format!("{:?}", board.d1.piece),
                        format!("{:?}", board.e1.piece),
                        format!("{:?}", board.f1.piece),
                        format!("{:?}", board.g1.piece),
                        format!("{:?}", board.h1.piece)
                    );
                }
                let mut line: String = String::new();
                io::stdin().read_line(&mut line).expect("Invalid move!");
                if line.split(" ").count() != 2 {
                    println!("Invalid move!");
                    continue;
                }

                let to: &str = line.split(" ").nth(1).unwrap();
                let from: &str = line.split(" ").nth(0).unwrap();
                if string_to_square(&board, from).piece == PieceType::None
                    || string_to_square(&board, from).color != state.turn
                {
                    println!("Invalid move!");
                    continue;
                } else {
                    move_piece(&mut board, from, to, &mut state);
                    if state.legal == false {
                        continue;
                    }
                    state.turn = Color::Black;
                    continue;
                }
            } else {
                {
                    println!("Black to move");
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h1.piece),
                        format!("{:?}", board.g1.piece),
                        format!("{:?}", board.f1.piece),
                        format!("{:?}", board.e1.piece),
                        format!("{:?}", board.d1.piece),
                        format!("{:?}", board.c1.piece),
                        format!("{:?}", board.b1.piece),
                        format!("{:?}", board.a1.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h2.piece),
                        format!("{:?}", board.g2.piece),
                        format!("{:?}", board.f2.piece),
                        format!("{:?}", board.e2.piece),
                        format!("{:?}", board.d2.piece),
                        format!("{:?}", board.c2.piece),
                        format!("{:?}", board.b2.piece),
                        format!("{:?}", board.a2.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h3.piece),
                        format!("{:?}", board.g3.piece),
                        format!("{:?}", board.f3.piece),
                        format!("{:?}", board.e3.piece),
                        format!("{:?}", board.d3.piece),
                        format!("{:?}", board.c3.piece),
                        format!("{:?}", board.b3.piece),
                        format!("{:?}", board.a3.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h4.piece),
                        format!("{:?}", board.g4.piece),
                        format!("{:?}", board.f4.piece),
                        format!("{:?}", board.e4.piece),
                        format!("{:?}", board.d4.piece),
                        format!("{:?}", board.c4.piece),
                        format!("{:?}", board.b4.piece),
                        format!("{:?}", board.a4.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h5.piece),
                        format!("{:?}", board.g5.piece),
                        format!("{:?}", board.f5.piece),
                        format!("{:?}", board.e5.piece),
                        format!("{:?}", board.d5.piece),
                        format!("{:?}", board.c5.piece),
                        format!("{:?}", board.b5.piece),
                        format!("{:?}", board.a5.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h6.piece),
                        format!("{:?}", board.g6.piece),
                        format!("{:?}", board.f6.piece),
                        format!("{:?}", board.e6.piece),
                        format!("{:?}", board.d6.piece),
                        format!("{:?}", board.c6.piece),
                        format!("{:?}", board.b6.piece),
                        format!("{:?}", board.a6.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h7.piece),
                        format!("{:?}", board.g7.piece),
                        format!("{:?}", board.f7.piece),
                        format!("{:?}", board.e7.piece),
                        format!("{:?}", board.d7.piece),
                        format!("{:?}", board.c7.piece),
                        format!("{:?}", board.b7.piece),
                        format!("{:?}", board.a7.piece)
                    );
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        format!("{:?}", board.h8.piece),
                        format!("{:?}", board.g8.piece),
                        format!("{:?}", board.f8.piece),
                        format!("{:?}", board.e8.piece),
                        format!("{:?}", board.d8.piece),
                        format!("{:?}", board.c8.piece),
                        format!("{:?}", board.b8.piece),
                        format!("{:?}", board.a8.piece)
                    );
                }
                let mut line: String = String::new();
                io::stdin().read_line(&mut line).expect("Invalid move!");

                let to: &str = line.split(" ").nth(1).unwrap();
                let from: &str = line.split(" ").nth(0).unwrap();
                if string_to_square(&board, from).piece == PieceType::None
                    || string_to_square(&board, from).color != state.turn
                {
                    println!("Invalid move!");
                    continue;
                } else {
                    move_piece(&mut board, from, to, &mut state);
                    if state.legal == false {
                        continue;
                    }
                    state.turn = Color::White;
                    continue;
                }
            }
        } else {
            if state.turn == Color::Black {
                state.turn = Color::White;
            } else {
                state.turn = Color::Black;
            };
            println!("{} wins!", format!("{:?}", state.turn));
            break;
        }
    }
}

fn move_piece(mut board: &mut Board, from: &str, to: &str, state: &mut State) {
    let legal_moves = get_legal_moves(&board, from);
    let mut is_legal: bool = false;
    let to_legal: &Square = string_to_square(&board, to);
    for l_square in legal_moves {
        if l_square == to_legal {
            is_legal = true;
        };
    }

    if is_legal {
        let board_copy = board.clone();
        let from_square: &Square = string_to_square(&board_copy, from);
        {
            let to_square: &mut Square = string_to_square_mut(&mut board, to);

            if to_square.piece == PieceType::King {
                state.win = true;
            }
            to_square.piece = from_square.piece;
            to_square.color = from_square.color;

            //Promotion
            {
                if from_square.piece == PieceType::Pawn
                    && from_square.color == Color::White
                    && to_square.rank == 8
                {
                    promote_pawn(to_square);
                }
                if from_square.piece == PieceType::Pawn
                    && from_square.color == Color::Black
                    && to_square.rank == 1
                {
                    promote_pawn(to_square);
                }
            }
        }
        //Castling
        {
            let to_square: &Square = string_to_square(&board_copy, to);
            if from_square.piece == PieceType::King
                && to_square.rank == 1
                && to_square.file == 'c'
                && from_square.has_moved == false
            {
                board.d1.piece = PieceType::Rook;
                board.d1.color = Color::White;
                board.a1.piece = PieceType::None;
                board.a1.color = Color::None;
            }
            if from_square.piece == PieceType::King
                && to_square.rank == 1
                && to_square.file == 'g'
                && from_square.has_moved == false
            {
                board.f1.piece = PieceType::Rook;
                board.f1.color = Color::White;
                board.h1.piece = PieceType::None;
                board.h1.color = Color::None;
            }
            if from_square.piece == PieceType::King
                && to_square.rank == 8
                && to_square.file == 'c'
                && from_square.has_moved == false
            {
                board.d8.piece = PieceType::Rook;
                board.d8.color = Color::Black;
                board.a8.piece = PieceType::None;
                board.a8.color = Color::None;
            }
            if from_square.piece == PieceType::King
                && to_square.rank == 8
                && to_square.file == 'g'
                && from_square.has_moved == false
            {
                board.f8.piece = PieceType::Rook;
                board.f8.color = Color::Black;
                board.h8.piece = PieceType::None;
                board.h8.color = Color::None;
            }
        }
        let from_square_2: &mut Square = string_to_square_mut(&mut board, from);

        from_square_2.piece = PieceType::None;
        from_square_2.color = Color::None;
        from_square_2.has_moved = true;
        state.legal = true;
    } else {
        println!("Invalid move!");
        state.legal = false;
    }
}

fn promote_pawn(square: &mut Square) {
    println!("Promote to piece: [Quen, Nite, Bish, Rook]");
    let mut line: String = String::new();
    io::stdin().read_line(&mut line).expect("Invalid piece!");
    if line.contains("Quen") {
        square.piece = PieceType::Quen;
    } else if line.contains("Bish") {
        square.piece = PieceType::Bish;
    } else if line.contains("Nite") {
        square.piece = PieceType::Nite;
    } else if line.contains("Rook") {
        square.piece = PieceType::Rook;
    } else {
        println!("Invalid piece!");
        promote_pawn(square);
    }
}

fn get_legal_moves<'a>(board: &'a Board, loc: &str) -> Vec<&'a Square> {
    let mut legal_moves: Vec<&Square> = Vec::new();
    let mut possible_moves: Vec<&Square> = Vec::new();
    let square: &Square = string_to_square(board, loc);
    match square.piece {
        PieceType::Nite => {
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 1), square.rank + 2),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 2), square.rank + 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 1), square.rank + 2),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 2), square.rank + 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 1), square.rank - 2),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 2), square.rank - 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 1), square.rank - 2),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 2), square.rank - 1),
            ));
        }
        PieceType::Bish => {
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank + i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank + i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank + i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank + i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank + i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank + i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank - i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank - i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank - i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank - i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank - i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank - i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
        }
        PieceType::Rook => {
            for i in 1..=8 {
                if string_to_square(board, &format!("{}{}", square.file, square.rank + i)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + i),
                    ));
                } else if string_to_square(board, &format!("{}{}", square.file, square.rank + i))
                    .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(board, &format!("{}{}", square.file, square.rank - i)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - i),
                    ));
                } else if string_to_square(board, &format!("{}{}", square.file, square.rank - i))
                    .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank),
                    ));
                    break;
                } else {
                    break;
                }
            }
        }
        PieceType::Quen => {
            for i in 1..=8 {
                if string_to_square(board, &format!("{}{}", square.file, square.rank + i)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + i),
                    ));
                } else if string_to_square(board, &format!("{}{}", square.file, square.rank + i))
                    .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(board, &format!("{}{}", square.file, square.rank - i)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - i),
                    ));
                } else if string_to_square(board, &format!("{}{}", square.file, square.rank - i))
                    .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank + i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank + i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank + i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank + i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank + i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank + i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank + i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank - i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank - i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, i), square.rank - i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, i), square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
            for i in 1..=8 {
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank - i),
                )
                .piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank - i),
                    ));
                } else if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, i), square.rank - i),
                )
                .color
                    != square.color
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, i), square.rank - i),
                    ));
                    break;
                } else {
                    break;
                }
            }
        }
        PieceType::King => {
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", square.file, square.rank + 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 1), square.rank),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", square.file, square.rank - 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 1), square.rank),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 1), square.rank + 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 1), square.rank + 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", add_file(square.file, 1), square.rank - 1),
            ));
            possible_moves.push(string_to_square(
                board,
                &format!("{}{}", sub_file(square.file, 1), square.rank - 1),
            ));
            //White queenside castle
            if {
                square.color == Color::White
                    && square.has_moved == false
                    && board.d1.piece == PieceType::None
                    && board.c1.piece == PieceType::None
                    && board.b1.piece == PieceType::None
                    && board.a1.has_moved == false
            } {
                possible_moves.push(&board.c1);
            }
            //White kingside castle
            if {
                square.color == Color::White
                    && square.has_moved == false
                    && board.f1.piece == PieceType::None
                    && board.g1.piece == PieceType::None
                    && board.h1.has_moved == false
            } {
                possible_moves.push(&board.g1);
            }
            //Black queenside castle
            if {
                square.color == Color::Black
                    && square.has_moved == false
                    && board.d8.piece == PieceType::None
                    && board.c8.piece == PieceType::None
                    && board.b8.piece == PieceType::None
                    && board.a8.has_moved == false
            } {
                possible_moves.push(&board.c8);
            }
            //Black kingside castle
            if {
                square.color == Color::Black
                    && square.has_moved == false
                    && board.f8.piece == PieceType::None
                    && board.g8.piece == PieceType::None
                    && board.h8.has_moved == false
            } {
                possible_moves.push(&board.g8);
            }
        }
        PieceType::Pawn => {
            if square.color == Color::White {
                if square.has_moved == false
                    && string_to_square(board, &format!("{}{}", square.file, square.rank + 1)).piece
                        == PieceType::None
                    && string_to_square(board, &format!("{}{}", square.file, square.rank + 2)).piece
                        == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + 2),
                    ));
                }
                if string_to_square(board, &format!("{}{}", square.file, square.rank + 1)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank + 1),
                    ));
                }
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, 1), square.rank + 1),
                )
                .piece
                    != PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, 1), square.rank + 1),
                    ));
                }
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, 1), square.rank + 1),
                )
                .piece
                    != PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, 1), square.rank + 1),
                    ));
                }
            }
            if square.color == Color::Black {
                if square.has_moved == false
                    && string_to_square(board, &format!("{}{}", square.file, square.rank - 1)).piece
                        == PieceType::None
                    && string_to_square(board, &format!("{}{}", square.file, square.rank - 2)).piece
                        == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - 2),
                    ));
                }
                if string_to_square(board, &format!("{}{}", square.file, square.rank - 1)).piece
                    == PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", square.file, square.rank - 1),
                    ));
                }
                if string_to_square(
                    board,
                    &format!("{}{}", add_file(square.file, 1), square.rank - 1),
                )
                .piece
                    != PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", add_file(square.file, 1), square.rank - 1),
                    ));
                }
                if string_to_square(
                    board,
                    &format!("{}{}", sub_file(square.file, 1), square.rank - 1),
                )
                .piece
                    != PieceType::None
                {
                    possible_moves.push(string_to_square(
                        board,
                        &format!("{}{}", sub_file(square.file, 1), square.rank - 1),
                    ));
                }
            }
        }
        PieceType::None => (),
    }
    for p_square in possible_moves {
        if p_square.color == square.color || p_square.rank == 9 || p_square.file == 'i' {
            continue;
        } else {
            legal_moves.push(p_square);
        }
    }
    return legal_moves;
}

fn string_to_square<'a>(board: &'a Board, square: &str) -> &'a Square {
    let rank = square.chars().nth(1).unwrap();
    let file = square.chars().nth(0).unwrap();
    match rank {
        '1' => match file {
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
        '2' => match file {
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
        '3' => match file {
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
        '4' => match file {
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
        '5' => match file {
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
        '6' => match file {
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
        '7' => match file {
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
        '8' => match file {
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

fn string_to_square_mut<'a>(board: &'a mut Board, square: &str) -> &'a mut Square {
    let rank = square.chars().nth(1).unwrap();
    let file = square.chars().nth(0).unwrap();
    match rank {
        '1' => match file {
            'a' => return &mut board.a1,
            'b' => return &mut board.b1,
            'c' => return &mut board.c1,
            'd' => return &mut board.d1,
            'e' => return &mut board.e1,
            'f' => return &mut board.f1,
            'g' => return &mut board.g1,
            'h' => return &mut board.h1,
            _ => return &mut board.i9,
        },
        '2' => match file {
            'a' => return &mut board.a2,
            'b' => return &mut board.b2,
            'c' => return &mut board.c2,
            'd' => return &mut board.d2,
            'e' => return &mut board.e2,
            'f' => return &mut board.f2,
            'g' => return &mut board.g2,
            'h' => return &mut board.h2,
            _ => return &mut board.i9,
        },
        '3' => match file {
            'a' => return &mut board.a3,
            'b' => return &mut board.b3,
            'c' => return &mut board.c3,
            'd' => return &mut board.d3,
            'e' => return &mut board.e3,
            'f' => return &mut board.f3,
            'g' => return &mut board.g3,
            'h' => return &mut board.h3,
            _ => return &mut board.i9,
        },
        '4' => match file {
            'a' => return &mut board.a4,
            'b' => return &mut board.b4,
            'c' => return &mut board.c4,
            'd' => return &mut board.d4,
            'e' => return &mut board.e4,
            'f' => return &mut board.f4,
            'g' => return &mut board.g4,
            'h' => return &mut board.h4,
            _ => return &mut board.i9,
        },
        '5' => match file {
            'a' => return &mut board.a5,
            'b' => return &mut board.b5,
            'c' => return &mut board.c5,
            'd' => return &mut board.d5,
            'e' => return &mut board.e5,
            'f' => return &mut board.f5,
            'g' => return &mut board.g5,
            'h' => return &mut board.h5,
            _ => return &mut board.i9,
        },
        '6' => match file {
            'a' => return &mut board.a6,
            'b' => return &mut board.b6,
            'c' => return &mut board.c6,
            'd' => return &mut board.d6,
            'e' => return &mut board.e6,
            'f' => return &mut board.f6,
            'g' => return &mut board.g6,
            'h' => return &mut board.h6,
            _ => return &mut board.i9,
        },
        '7' => match file {
            'a' => return &mut board.a7,
            'b' => return &mut board.b7,
            'c' => return &mut board.c7,
            'd' => return &mut board.d7,
            'e' => return &mut board.e7,
            'f' => return &mut board.f7,
            'g' => return &mut board.g7,
            'h' => return &mut board.h7,
            _ => return &mut board.i9,
        },
        '8' => match file {
            'a' => return &mut board.a8,
            'b' => return &mut board.b8,
            'c' => return &mut board.c8,
            'd' => return &mut board.d8,
            'e' => return &mut board.e8,
            'f' => return &mut board.f8,
            'g' => return &mut board.g8,
            'h' => return &mut board.h8,
            _ => return &mut board.i9,
        },
        _ => return &mut board.i9,
    };
}

fn add_file(a: char, b: i8) -> char {
    let mut value: i8;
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

fn sub_file(a: char, b: i8) -> char {
    let mut value: i8;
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
            has_moved: false,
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
            has_moved: false,
        },
        b1: Square {
            file: 'b',
            rank: 1,
            piece: PieceType::Nite,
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
            piece: PieceType::Nite,
            color: Color::Black,
            has_moved: true,
        },
        c1: Square {
            file: 'c',
            rank: 1,
            piece: PieceType::Bish,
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
            piece: PieceType::Bish,
            color: Color::Black,
            has_moved: true,
        },
        d1: Square {
            file: 'd',
            rank: 1,
            piece: PieceType::Quen,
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
            piece: PieceType::Quen,
            color: Color::Black,
            has_moved: true,
        },
        e1: Square {
            file: 'e',
            rank: 1,
            piece: PieceType::King,
            color: Color::White,
            has_moved: false,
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
            has_moved: false,
        },
        f1: Square {
            file: 'f',
            rank: 1,
            piece: PieceType::Bish,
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
            piece: PieceType::Bish,
            color: Color::Black,
            has_moved: true,
        },
        g1: Square {
            file: 'g',
            rank: 1,
            piece: PieceType::Nite,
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
            piece: PieceType::Nite,
            color: Color::Black,
            has_moved: true,
        },
        h1: Square {
            file: 'h',
            rank: 1,
            piece: PieceType::Rook,
            color: Color::White,
            has_moved: false,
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
            has_moved: false,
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
