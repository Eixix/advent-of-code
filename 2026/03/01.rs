use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
struct RectBoard {
    dim_x: usize,
    dim_y: usize,
    board: Vec<Vec<char>>,
}

impl RectBoard {
    fn new(board_vec: Vec<Vec<char>>) -> RectBoard {
        RectBoard {
            dim_x: board_vec[0].len(),
            dim_y: board_vec.len(),
            board: board_vec,
        }
    }

    fn find_next_right(&self, pos_x: usize, pos_y: usize) -> Option<usize> {
        let column_iter = &mut self.board[pos_y].iter().skip(pos_x + 1);
        column_iter.position(|el| el == &'#')
    }

    fn find_next_bottom(&self, pos_x: usize, pos_y: usize) -> Option<usize> {
        let row_iter = &mut self.board.iter().map(|row| row[pos_x]).skip(pos_y + 1);
        row_iter.position(|el| el == '#')
    }

    fn find_bottom_partner(&self, pos_x: usize, pos_y: usize, distance: usize) -> Option<bool> {
        let pos_x_to_search = pos_x + distance;
        Some(self.board.get(pos_y)?.get(pos_x_to_search)? == &'#')
    }

    fn find_diagonal_partner(&self, pos_x: usize, pos_y: usize, distance: usize) -> Option<bool> {
        let pos_x_to_search = pos_x + distance;
        let pos_y_to_search = pos_y + distance;
        Some(self.board.get(pos_y_to_search)?.get(pos_x_to_search)? == &'#')
    }
}

fn main() -> io::Result<()> {
    let file = File::open("03/test.txt")?;
    let reader = BufReader::new(file);

    let lines: Vec<Vec<char>> = reader
        .lines()
        .filter(|line| line.is_ok())
        .map(|line| match line {
            Ok(x) => x.chars().collect(),
            Err(_) => unreachable!(),
        })
        .collect();

    let board = RectBoard::new(lines);

    println!("{:?}", &board);
    let mut rectangles = 0;

    for (i, row) in board.board.iter().enumerate() {
        for (j, entry) in row.iter().enumerate() {
            if entry == &'#' {
                let search_radius = board.find_next_right(j, i);
                match search_radius {
                    Some(distance) => {
                        if board.find_bottom_partner(j, i, distance).is_some() {
                            rectangles += 1;
                        }
                    }
                    None => continue,
                }
            }
        }
    }

    Ok(())
}
