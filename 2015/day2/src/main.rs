use std::{
    cmp, env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

fn main() -> Result<(), AppError> {
    let path_buf = read_input().unwrap_or_else(|| PathBuf::from("./src/input.txt"));
    let path = Path::new(&path_buf);

    let input = get_input(&path)?;
    let solution = solve(&input)?;

    println!("{solution:?}");

    Ok(())
}

fn read_input() -> Option<PathBuf> {
    env::args().nth(1).map(PathBuf::from)
}

fn get_input(path: &Path) -> Result<String, io::Error> {
    let mut file = fs::File::open(path)?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;

    Ok(buf)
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

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Domain(DomainError),
}

#[derive(Debug, Eq, PartialEq)]
struct DimensionError {
    dimension: Dimensions,
    error: DimensionErrorKind,
    line: usize,
}

#[derive(Debug, Eq, PartialEq)]
enum DimensionErrorKind {
    NotFound,
    UnexpectedValue,
    ParseValueError,
}

#[derive(Debug, Eq, PartialEq)]
enum Dimensions {
    Length,
    Height,
    Width,
    Other,
}

#[derive(Debug, Eq, PartialEq)]
enum DomainError {
    Dimension(DimensionError),
}

#[derive(Debug, Eq, PartialEq)]
struct Solution {
    wrapping_paper_square: u32,
    paper_feet_with_ribbon: u32,
}

fn solve(input: &str) -> Result<Solution, DomainError> {
    let mut wrapping_paper_square = 0u32;
    let mut paper_feet_with_ribbon = 0u32;

    for (idx, line) in input.lines().enumerate() {
        let step = idx + 1;

        if line.trim().is_empty() {
            continue;
        }

        let mut split = line.split("x");

        let Some(length) = split.next() else {
            return Err(DomainError::Dimension(DimensionError {
                dimension: Dimensions::Length,
                error: DimensionErrorKind::NotFound,
                line: step,
            }));
        };

        let Some(height) = split.next() else {
            return Err(DomainError::Dimension(DimensionError {
                dimension: Dimensions::Height,
                error: DimensionErrorKind::NotFound,
                line: step,
            }));
        };

        let Some(width) = split.next() else {
            return Err(DomainError::Dimension(DimensionError {
                dimension: Dimensions::Width,
                error: DimensionErrorKind::NotFound,
                line: step,
            }));
        };

        if let Some(_) = split.next() {
            return Err(DomainError::Dimension(DimensionError {
                dimension: Dimensions::Other,
                error: DimensionErrorKind::UnexpectedValue,
                line: step,
            }));
        };

        let length = length.to_string().parse::<u32>().map_err(|_| {
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Length,
                error: DimensionErrorKind::ParseValueError,
                line: step,
            })
        })?;

        let height = height.to_string().parse::<u32>().map_err(|_| {
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Height,
                error: DimensionErrorKind::ParseValueError,
                line: step,
            })
        })?;

        let width = width.to_string().parse::<u32>().map_err(|_| {
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Width,
                error: DimensionErrorKind::ParseValueError,
                line: step,
            })
        })?;

        let first_side = length * width;
        let second_side = height * length;
        let third_side = width * height;
        let extra_paper = cmp::min(first_side, cmp::min(second_side, third_side));

        wrapping_paper_square += 2 * (first_side + second_side + third_side) + extra_paper;

        let mut list = [length, width, height];
        list.sort();

        let ribbon_square_feet = list.iter().product::<u32>();
        paper_feet_with_ribbon += 2 * (list[0] + list[1]) + ribbon_square_feet;
    }

    Ok(Solution {
        wrapping_paper_square,
        paper_feet_with_ribbon,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_line() -> Result<(), DomainError> {
        let input = r#"
            
 "#;

        assert_eq!(
            solve(&input)?,
            Solution {
                wrapping_paper_square: 0,
                paper_feet_with_ribbon: 0,
            }
        );

        Ok(())
    }

    #[test]
    fn calculate_line() -> Result<(), DomainError> {
        let input = r#"
2x3x4
"#;
        assert_eq!(
            solve(&input)?,
            Solution {
                wrapping_paper_square: 58,
                paper_feet_with_ribbon: 34,
            }
        );

        Ok(())
    }

    #[test]
    fn parse_dimension_value_error() {
        let input = "x2x4";

        assert_eq!(
            solve(&input).unwrap_err(),
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Length,
                error: DimensionErrorKind::ParseValueError,
                line: 1
            })
        );

        let input = "2x3";

        assert_eq!(
            solve(&input).unwrap_err(),
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Width,
                error: DimensionErrorKind::ParseValueError,
                line: 1
            })
        );
    }

    #[test]
    fn unexpected_dimension() {
        let input = "1x2x3x4";

        assert_eq!(
            solve(&input).unwrap_err(),
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Other,
                error: DimensionErrorKind::UnexpectedValue,
                line: 1
            })
        );

        let input = "1x2x3x";

        assert_eq!(
            solve(&input).unwrap_err(),
            DomainError::Dimension(DimensionError {
                dimension: Dimensions::Other,
                error: DimensionErrorKind::UnexpectedValue,
                line: 1
            })
        )
    }
}
