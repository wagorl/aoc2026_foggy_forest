use std::{collections::HashSet, env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("input")?;
    // 1 => first half of puzzle / 2 => second half of puzzle
    let mode = env::args().nth(1).unwrap_or_else(|| "1".to_string());

    let count = count_squares(&contents, &mode);

    println!("Count of all squares: {count}");

    Ok(())
}

type Point = (i32, i32);

fn count_squares(forest: &str, mode: &str) -> usize {
    let mut hashes: Vec<Point> = Vec::new();

    for (y, line) in forest.lines().enumerate() {
        for (x, ch) in line.trim().chars().enumerate() {
            if ch == '#' {
                hashes.push((x as i32, y as i32));
            }
        }
    }

    // copy the vector as a hash set to improve square corner lookup from average O(n) -> O(1)
    let hash_set : HashSet<Point> = hashes.iter().copied().collect();
    let mut count = 0;

    for (i, &first) in hashes.iter().enumerate() {
        for &second in &hashes[i + 1..] {
            if is_unique_square_for_diagonal(first, second, &hash_set, &mode) {
                count += 1;
            }
        }
    }

    count
}

fn is_unique_square_for_diagonal(first: Point, second: Point, corner_candidates: &HashSet<Point>, mode: &str) -> bool {
    let (x1, y1) = first;
    let (x2, y2) = second;

    let dx = x2 - x1;
    let dy = y2 - y1;

    // the first half of the puzzle requires the squares to not be rotated, meaning its diagonals have to be of the same length
    if mode == "1" && dx.abs() != dy.abs() {
        return false;
    }

    let nx3 = x1 + x2 - dy;
    let ny3 = y1 + y2 + dx;
    let nx4 = x1 + x2 + dy;
    let ny4 = y1 + y2 - dx;

    if nx3 % 2 != 0 || ny3 % 2 != 0 || nx4 % 2 != 0 || ny4 % 2 != 0 {
        return false;
    }

    // square does not fall in between grid points
    let third = (nx3 / 2, ny3 / 2);
    let fourth = (nx4 / 2, ny4 / 2);

    if !corner_candidates.contains(&third) || !corner_candidates.contains(&fourth) {
        return false;
    }

    // count only one of the square's two diagonals
    ordered_pair(first, second) < ordered_pair(third, fourth)
}

fn ordered_pair(a: Point, b: Point) -> (Point, Point) {
    if a < b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_squares_empty() {
        let forest = r#"...
        ...
        ..."#;

        assert_eq!(0, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_2by2_all_hashes() {
        let forest = r#"##
        ##"#;

        assert_eq!(1, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_2by2_missing_corner() {
        let forest = r#"##
        .#"#;

        assert_eq!(0, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_3by3_all_hashes() {
        let forest = r#"###
        ###
        ###"#;

        assert_eq!(6, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_3by3_all_hashes_not_rotated() {
        let forest = r#"###
        ###
        ###"#;

        assert_eq!(5, count_squares(&forest, "1"));
    }

    #[test]
    fn test_count_squares_3by3_diamond() {
        let forest = r#".#.
        #.#
        .#."#;

        assert_eq!(1, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_3by3_diamond_not_rotated() {
        let forest = r#".#.
        #.#
        .#."#;

        assert_eq!(0, count_squares(&forest, "1"));
    }

    #[test]
    fn test_count_squares_7by7_all_hashes() {
        let forest = r#"#######
        #######
        #######
        #######
        #######
        #######
        #######"#;

        assert_eq!(196, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_7by7_all_hashes_not_rotated() {
        let forest = r#"#######
        #######
        #######
        #######
        #######
        #######
        #######"#;

        assert_eq!(91, count_squares(&forest, "1"));
    }

    #[test]
    fn test_count_squares_7by7_only_one_diagonal() {
        let forest = r#"#......
        .......
        .......
        .......
        .......
        .......
        ......#"#;

        assert_eq!(0, count_squares(&forest, "2"));
    }

    #[test]
    fn test_count_squares_7by7_two_diagonals() {
        let forest = r#"#.....#
        .......
        .......
        .......
        .......
        .......
        #.....#"#;

        assert_eq!(1, count_squares(&forest, "2"));
    }
}