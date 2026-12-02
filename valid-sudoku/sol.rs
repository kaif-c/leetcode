pub struct Solution;

impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        // INFO:
        // Check each column
        // Check each row
        // Check each block

        // We know the contraint 0->9
        let mut found_num = [false; 9];
        // Loop column
        for row in 0..9 {
            for column in 0..9 {
                if !Self::is_box_valid(&board, row, column, &mut found_num) {
                    return false;
                }
            }
            found_num = [false; 9];
        }

        // Loop row
        for column in 0..9 {
            for row in 0..9 {
                if !Self::is_box_valid(&board, row, column, &mut found_num) {
                    return false;
                }
            }
            found_num = [false; 9];
        }

        // Loop blocks
        for column_ind in 0..3 {
            for row_ind in 0..3 {
                for column in (column_ind * 3)..(column_ind * 3 + 3) {
                    for row in (row_ind * 3)..(row_ind * 3 + 3) {
                        if !Self::is_box_valid(&board, row, column, &mut found_num) {
                            return false;
                        }
                    }
                }
                found_num = [false; 9];
            }
        }

        return true;
    }

    fn is_box_valid(board: &Vec<Vec<char>>, row: usize, column: usize, found_num: &mut [bool; 9]) -> bool {
        // Empty
        if board[row][column] == '.' {
            return true;
        }
        // Check if num already exists
        if found_num[board[row][column] as usize - ('1' as usize)] {
            return false;
        } 
        // Set that its found
        found_num[board[row][column] as usize - ('1' as usize)] = true;
        return true;
    }
}
