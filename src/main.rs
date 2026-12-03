use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("input")?;

    let forest = read_forest_matrix(&contents)?;
    let count = count_all_matches_in_forest(&forest);

    println!("Square tree matches in forest: {count}");

    Ok(())
}

fn count_all_matches_in_forest(forest: &[Vec<char>]) -> usize {
    let mut count = 0;

    for window in 2..=forest.len() {
        let window = create_window_matrix(window).unwrap();
        count += count_matches(&forest, &window);
    }

    count
}

fn count_matches(forest: &[Vec<char>], window: &[Vec<char>]) -> usize {
    let size = window.len();

    if size == 0
        || window.iter().any(|row| row.len() != size)
        || size > forest.len() {
        return 0;
    }

    let last = size - 1;
    let mut count = 0;

    for row in 0..=forest.len() - size {
        for col in 0..=forest.len() - size {
            let matches_here =
                forest[row][col] == window[0][0]
                && forest[row][col + last] == window[0][last]
                && forest[row + last][col] == window[last][0]
                && forest[row + last][col + last] == window[last][last];

            if matches_here {
                count += 1;
            }
        }
    }

    count
}

fn create_window_matrix(size: usize) -> Result<Vec<Vec<char>>, &'static str> {
    if size < 2 {
        return Err("window size must be at least 2");
    }

    let mut window = vec![vec!['.'; size]; size];
    window[0][0] = '#';
    window[0][size - 1] = '#';
    window[size - 1][0] = '#';
    window[size - 1][size - 1] = '#';

    Ok(window)
}

fn read_forest_matrix(contents: &str) -> Result<Vec<Vec<char>>, &'static str> {
    let matrix: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let n = matrix.len();
    if matrix.iter().any(|row| row.len() != n) {
        // probably not really a precondition, but it simplifies algorithm later on
        return Err("forest must have the same number of characters in every row, and rows must equal columns".into());
    }
    if n == 1 {
        return Err("size of forest needs to be 2x2 or more");
    }

    Ok(matrix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_all_30_matches_in_all_tree_5by5_forest() {
        let forest = vec![vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#']];

        assert_eq!(30, count_all_matches_in_forest(&forest));
    }

    #[test]
    fn test_count_matches_no_match_window_2() {
        let window = create_window_matrix(2).unwrap();
        let forest = vec![vec!['#','.','.','#'], vec!['.','.','.','.'], vec!['.','.','.','.'], vec!['#','.','.','#']];

        assert_eq!(0, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_one_match_window_4() {
        let window = create_window_matrix(4).unwrap();
        let forest = vec![vec!['#','.','.','#'], vec!['.','.','.','.'], vec!['.','.','.','.'], vec!['#','.','.','#']];

        assert_eq!(1, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_one_matches_window_5() {
        let window = create_window_matrix(5).unwrap();
        let forest = vec![vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#']];

        assert_eq!(1, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_four_matches_window_4() {
        let window = create_window_matrix(4).unwrap();
        let forest = vec![vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#']];

        assert_eq!(4, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_nine_matches_window_3() {
        let window = create_window_matrix(3).unwrap();
        let forest = vec![vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#']];

        assert_eq!(9, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_sixteens_matches() {
        let window = create_window_matrix(2).unwrap();
        let forest = vec![vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#'], vec!['#','#','#','#','#']];

        assert_eq!(16, count_matches(&forest, &window));
    }

    #[test]
    fn test_count_matches_four_matches() {
        let window = create_window_matrix(3).unwrap();
        let forest = vec![vec!['#','.','#','.','#'], vec!['.','.','.','.','.'], vec!['#','.','#','.','#'], vec!['.','.','.','.','.'], vec!['#','.','#','.','#']];

        assert_eq!(4, count_matches(&forest, &window));
    }

    #[test]
    fn test_create_window_matrix_size_4() {
        let matrix = create_window_matrix(4).unwrap();

        assert_eq!(matrix, vec![vec!['#','.','.','#'], vec!['.','.','.','.'], vec!['.','.','.','.'], vec!['#','.','.','#']]);
    }

    #[test]
    fn test_create_window_matrix_size_3() {
        let matrix = create_window_matrix(3).unwrap();

        assert_eq!(matrix, vec![vec!['#','.','#'], vec!['.','.','.'], vec!['#','.','#']]);
    }

    #[test]
    fn test_create_window_matrix_size_2() {
        let matrix = create_window_matrix(2).unwrap();

        assert_eq!(matrix, vec![vec!['#','#'], vec!['#','#']]);
    }

    #[test]
    fn test_create_window_matrix_size_too_small() {
        let result = create_window_matrix(1);

        assert_eq!(result, Err("window size must be at least 2"));
    }

    #[test]
    fn test_read_forest_matrix_too_small() {
        let result = read_forest_matrix("1\n");

        assert_eq!(result, Err("size of forest needs to be 2x2 or more"));
    }

    #[test]
    fn test_read_forest_matrix_2x2() {
        let matrix = read_forest_matrix("11\n11\n").unwrap();

        assert_eq!(matrix, vec![vec!['1','1'], vec!['1','1']]);
    }

    #[test]
    fn test_read_forest_matrix_non_square() {
        let result = read_forest_matrix("111\n111\n");

        assert_eq!(result, Err("forest must have the same number of characters in every row, and rows must equal columns"));
    }
}