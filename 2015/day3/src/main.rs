use std::{
    collections::HashSet,
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

fn get_path() -> Option<PathBuf> {
    env::args().nth(1).map(PathBuf::from)
}

fn get_input(path: &Path) -> Result<String, io::Error> {
    let mut file = fs::File::open(path)?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;

    Ok(buf)
}

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Domain(DomainError),
}

#[derive(Debug, Eq, PartialEq)]
enum DomainError {
    UnexpectedCharacter { character: char, position: usize },
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<DomainError> for AppError {
    fn from(value: DomainError) -> Self {
        Self::Domain(value)
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Solution {
    unique_houses_count: u32,
    robo_santa_unique_houses_count: u32,
}

fn solve(input: &str) -> Result<Solution, DomainError> {
    let mut unique_houses = HashSet::new();
    let (mut x, mut y) = (0, 0);
    let mut robo_santa_unique_houses = HashSet::new();

    for (idx, ch) in input.chars().enumerate() {
        if idx % 2 == 0 {
            match ch {
                '^' => {
                    x += 1;
                }
                'v' => {
                    x -= 1;
                }
                '>' => {
                    y += 1;
                }
                '<' => {
                    y -= 1;
                }
                ' ' | '\r' | '\t' | '\n' => continue,
                char => {
                    return Err(DomainError::UnexpectedCharacter {
                        character: char,
                        position: idx + 1,
                    });
                }
            }

            unique_houses.insert((x, y));
        } else {
            match ch {
                '^' => {
                    x += 1;
                }
                'v' => {
                    x -= 1;
                }
                '>' => {
                    y += 1;
                }
                '<' => {
                    y -= 1;
                }
                ' ' | '\r' | '\t' | '\n' => continue,
                char => {
                    return Err(DomainError::UnexpectedCharacter {
                        character: char,
                        position: idx + 1,
                    });
                }
            }

            robo_santa_unique_houses.insert((x, y));
        }
    }

    let x = unique_houses
        .union(&robo_santa_unique_houses)
        .collect::<HashSet<_>>();

    println!("x: {:?}", x.len() + 1);

    Ok(Solution {
        unique_houses_count: unique_houses.len() as u32 + 1,
        robo_santa_unique_houses_count: robo_santa_unique_houses.len() as u32 + 1,
    })
}

fn main() -> Result<(), AppError> {
    let path_buf = get_path().unwrap_or_else(|| PathBuf::from("./src/input.txt"));
    let path = Path::new(&path_buf);
    let input = get_input(path)?;
    let solution = solve(&input)?;
    println!("solution: {:?}", solution);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unexpected_character() {
        let input = "<>x";
        assert_eq!(
            solve(input).unwrap_err(),
            DomainError::UnexpectedCharacter {
                character: 'x',
                position: 3,
            }
        );
    }

    #[test]
    fn calculate_houses() -> Result<(), DomainError> {
        let input = "<>";
        assert_eq!(
            solve(input)?,
            Solution {
                unique_houses_count: 3,
                robo_santa_unique_houses_count: 0,
            }
        );

        Ok(())
    }

    #[test]
    fn calculate_unique_houses() -> Result<(), DomainError> {
        let input = "<><><";
        assert_eq!(
            solve(input)?,
            Solution {
                unique_houses_count: 3,
                robo_santa_unique_houses_count: 0,
            }
        );

        Ok(())
    }

    #[test]
    fn calculate_one_house() -> Result<(), DomainError> {
        let input = "<";
        assert_eq!(
            solve(input)?,
            Solution {
                unique_houses_count: 2,
                robo_santa_unique_houses_count: 0,
            }
        );

        Ok(())
    }
}
