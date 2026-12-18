use std::{cmp::Ordering, collections::HashSet};

struct Solution;

const DIRECTIONS: &[(i32, i32)] = &[(0, -1), (1, 0), (0, 1), (-1, 0)];

fn search(
    board: &Vec<Vec<char>>,
    (r, c): (usize, usize),
    word: &String,
    start_indexes: (usize, usize),
    path_word: String,
    checked_indexes: &mut Vec<Vec<bool>>,
) -> bool {
    if !word.contains(&path_word) {
        return false;
    }

    if path_word.cmp(word) == Ordering::Equal {
        return true;
    }

    let (i, j) = start_indexes;

    for &(dir_i, dir_j) in DIRECTIONS {
        match (i as i32 + dir_i, j as i32 + dir_j) {
            (ii, jj)
                if ii >= 0
                    && ii <= r as i32 - 1
                    && jj >= 0
                    && jj <= c as i32 - 1
                    && !checked_indexes[ii as usize][jj as usize] =>
            {
                let p_word = format!("{}{}", path_word, board[ii as usize][jj as usize]);
                checked_indexes[ii as usize][jj as usize] = true;
                if search(
                    board,
                    (r, c),
                    word,
                    (ii as usize, jj as usize),
                    p_word,
                    checked_indexes,
                ) {
                    return true;
                }
                checked_indexes[ii as usize][jj as usize] = false;
            }
            _ => {}
        }
    }

    false
}

impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        if word.len() == 0 {
            return false;
        }
        if board.len() == 0 {
            return false;
        }

        let hs: HashSet<char> = word.chars().collect();

        for chr in hs {
            let mut has_char = false;
            for row in board.iter() {
                if row.contains(&chr) {
                    has_char = true;
                    break;
                }
            }
            if !has_char {
                return false;
            }
        }

        let first_row = board.first().unwrap();
        let (m, n) = (board.len(), first_row.len());
        let first_char = word.chars().next().unwrap();
        let mut checked_indexes: Vec<Vec<bool>> = vec![vec![false; n]; m];

        for (i, row) in board.iter().enumerate() {
            if !row.contains(&first_char) {
                continue;
            }
            for (j, c) in row.iter().enumerate() {
                if *c == first_char {
                    let path_word = c.to_string();
                    checked_indexes[i][j] = true;
                    if search(
                        &board,
                        (m, n),
                        &word,
                        (i, j),
                        path_word,
                        &mut checked_indexes,
                    ) {
                        return true;
                    }
                    checked_indexes[i][j] = false;
                }
            }
        }

        false
    }
}

fn main() {
    let input = vec![
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
    ];
    assert!(!Solution::exist(input, String::from("AAAAAAAAAAAAAAB")));
}

#[test]
fn test() {
    let input = vec![
        vec!['A', 'B', 'C', 'E'],
        vec!['S', 'F', 'C', 'S'],
        vec!['A', 'D', 'E', 'E'],
    ];
    assert!(Solution::exist(input, String::from("ABCCED")));

    let input = vec![
        vec!['A', 'B', 'C', 'E'],
        vec!['S', 'F', 'C', 'S'],
        vec!['A', 'D', 'E', 'E'],
    ];
    assert!(!Solution::exist(input, String::from("ABCB")));

    let input = vec![
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
        vec!['A', 'A', 'A', 'A', 'A', 'A'],
    ];
    assert!(!Solution::exist(input, String::from("AAAAAAAAAAAAAAB")));

    let input = vec![vec!['a', 'b'], vec!['c', 'd']];
    assert!(Solution::exist(input, String::from("dbac")));
}
