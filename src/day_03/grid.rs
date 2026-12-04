use std::collections::HashSet;

type Position2D = (isize, isize);

pub struct Grid {
    occupied: Vec<Position2D>,
}

impl Grid {
    pub fn from_string(input: &str) -> Self {
        let mut occupied = vec![];

        input.lines().enumerate().for_each(|(y, line)| {
            line.chars()
                .enumerate()
                .for_each(|(x, character)| match character {
                    '#' => {
                        occupied.push((x as isize, y as isize));
                    }
                    _ => {}
                });
        });

        Self { occupied }
    }
}

fn is_simple_square(a: &Position2D, b: &Position2D, occupied: &HashSet<Position2D>) -> bool {
    let side_length = b.0 - a.0;
    let bottom_left = (a.0, a.1 + side_length);
    let bottom_right = (b.0, b.1 + side_length);

    occupied.contains(&bottom_left) && occupied.contains(&bottom_right)
}

fn is_rotated_square(a: &Position2D, b: &Position2D, occupied: &HashSet<Position2D>) -> bool {
    let (x_a, y_a) = *a;
    let (x_b, y_b) = *b;

    if x_a > x_b || y_a > y_b {
        return false;
    }

    let dx = x_b - x_a;
    let dy = y_b - y_a;

    if dx == 0 && dy == 0 {
        return false;
    }

    if x_b < dy {
        return false;
    }

    let x_c = x_b - dy;
    let y_c = y_b + dx;
    let c = (x_c, y_c);

    if x_c < dx || y_c < dy {
        return false;
    }

    let d = (x_c - dx, y_c - dy);

    occupied.contains(&c) && occupied.contains(&d)
}

impl Grid {
    fn occupied_hash(&self) -> HashSet<Position2D> {
        self.occupied.clone().into_iter().collect()
    }

    pub fn count_squares(&self) -> usize {
        let mut occupied_hash = self.occupied_hash();

        self.occupied
            .iter()
            .enumerate()
            .map(|(index, a)| {
                occupied_hash.remove(a);

                self.occupied
                    .iter()
                    .skip(index + 1)
                    .take_while(|b| a.1 == b.1)
                    .filter(|b| is_simple_square(a, b, &occupied_hash))
                    .count()
            })
            .sum()
    }

    pub fn count_rotated_squares(&self) -> usize {
        let mut occupied_hash = self.occupied_hash();

        self.occupied
            .iter()
            .enumerate()
            .map(|(index, a)| {
                occupied_hash.remove(a);

                self.occupied
                    .iter()
                    .skip(index + 1)
                    .filter(|b| is_rotated_square(a, b, &occupied_hash))
                    .count()
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_squares() {
        let input = ".....\n.....\n.....\n.##..\n.##..\n.....";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_squares(), 1);

        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_squares(), 5);
    }

    #[test]
    fn counts_squares_any_rotation() {
        let input = ".#...\n....#\n.....\n#....\n...#.";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_rotated_squares(), 1);

        let input = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_rotated_squares(), 6);

        let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_rotated_squares(), 5);

        let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        let grid = Grid::from_string(input);
        assert_eq!(grid.count_rotated_squares(), 196);
    }
}
