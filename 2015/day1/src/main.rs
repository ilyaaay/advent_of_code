use std::{env, fmt::Display, fs, io, path::PathBuf};

#[derive(Debug, PartialEq, Eq)]
struct Solution {
    final_floor: i32,
    first_basement_position: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
enum DomainError {
    UnexpectedCharacter { character: char, position: usize },
}

impl std::error::Error for DomainError {}

impl Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::UnexpectedCharacter {
                character,
                position,
            } => write!(
                f,
                "unexpected character {:?} at position {}",
                character, position
            ),
        }
    }
}

#[derive(Debug)]
enum AppError {
    Domain(DomainError),
    Io(io::Error),
}

impl Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Domain(err) => write!(f, "{err}"),
            AppError::Io(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for AppError {}

fn get_input_path() -> Option<PathBuf> {
    env::args().nth(1).map(PathBuf::from)
}

fn solve(input: &str) -> Result<Solution, DomainError> {
    let mut floor = 0;
    let mut first_basement_position = None;
    let mut step = 0;

    for ch in input.chars() {
        let delta = match ch {
            '(' => 1,
            ')' => -1,
            '\n' | '\r' | '\t' | ' ' => continue,
            unexpected => {
                return Err(DomainError::UnexpectedCharacter {
                    character: unexpected,
                    position: step + 1,
                });
            }
        };

        step += 1;
        floor += delta;

        if floor < 0 && first_basement_position.is_none() {
            first_basement_position = Some(step);
        }
    }

    Ok(Solution {
        final_floor: floor,
        first_basement_position,
    })
}

impl From<DomainError> for AppError {
    fn from(value: DomainError) -> Self {
        Self::Domain(value)
    }
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

fn main() -> Result<(), AppError> {
    let file_path = get_input_path().unwrap_or_else(|| PathBuf::from("./src/input.txt"));

    let input = fs::read_to_string(&file_path)?;
    let solution = solve(&input)?;

    println!("part 1: {}", solution.final_floor);

    match solution.first_basement_position {
        Some(position) => println!("part 2: {position}"),
        None => println!("part 2: basement never reached"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{DomainError, Solution, solve};

    #[test]
    fn invalid_input_character() {
        assert_eq!(
            solve("a"),
            Err(DomainError::UnexpectedCharacter {
                character: 'a',
                position: 1
            })
        )
    }

    #[test]
    fn empty_input() {
        assert_eq!(
            solve(""),
            Ok(Solution {
                final_floor: 0,
                first_basement_position: None
            })
        )
    }

    #[test]
    fn calculate_floor() {
        let input = "((((";
        assert_eq!(
            solve(input),
            Ok(Solution {
                final_floor: 4,
                first_basement_position: None
            })
        );
    }

    #[test]
    fn calculate_with_basement_position() {
        let input = "(((()))))(((";
        assert_eq!(
            solve(input),
            Ok(Solution {
                final_floor: 2,
                first_basement_position: Some(9)
            })
        );
    }

    #[test]
    fn calculate_with_skipped_chars() {
        let input = "\t(\r      (\n )";
        assert_eq!(
            solve(input),
            Ok(Solution {
                final_floor: 1,
                first_basement_position: None
            })
        );
    }
}
