use anyhow::{anyhow, bail, Result};
use clap::{ArgAction, Parser};
use std::{
    cmp::Ordering,
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Write},
    process::ExitCode,
};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// Rust version of `comm`
pub struct Args {
    /// Input file 1
    #[arg()]
    file1: String,

    /// Input file 2
    #[arg()]
    file2: String,

    /// Show column 1
    #[arg(short('1'), action(ArgAction::SetTrue))]
    show_col1: bool,

    /// Show column 2
    #[arg(short('2'), action(ArgAction::SetTrue))]
    show_col2: bool,

    /// Show column 3
    #[arg(short('3'), action(ArgAction::SetTrue))]
    show_col3: bool,

    /// Case-insensitive comparison of lines
    #[arg(short, long)]
    insensitive: bool,

    /// Output delimiter
    #[arg(short, long("output-delimiter"), default_value = "\t")]
    delimiter: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Column {
    One,
    Two,
    Three,
}

/// Which columns to print, and the delimiter that indents them
struct Layout {
    show: [bool; 3],
    delimiter: Vec<u8>,
}

impl Layout {
    /// Writes `text` in its column, after one delimiter for each shown
    /// column to its left, as comm does. Hidden columns print nothing.
    fn write(
        &self,
        out: &mut impl Write,
        col: Column,
        text: &[u8],
    ) -> io::Result<()> {
        let index = col as usize;
        if !self.show[index] {
            return Ok(());
        }
        let indent = self.show[..index].iter().filter(|&&s| s).count();
        for _ in 0..indent {
            out.write_all(&self.delimiter)?;
        }
        out.write_all(text)?;
        out.write_all(b"\n")
    }
}

/// One input line and the key it is compared by
#[derive(Debug)]
struct Line {
    text: Vec<u8>,
    /// The lowercased text, with --insensitive
    folded: Option<Vec<u8>>,
}

impl Line {
    fn key(&self) -> &[u8] {
        self.folded.as_deref().unwrap_or(&self.text)
    }
}

/// A sorted input file, read line by line as bytes
struct Input {
    name: String,
    reader: Box<dyn BufRead>,
    line_num: usize,
    insensitive: bool,
}

impl Input {
    fn open(name: &str, insensitive: bool) -> Result<Self> {
        let reader: Box<dyn BufRead> = match name {
            "-" => Box::new(BufReader::new(io::stdin())),
            _ => Box::new(BufReader::new(
                File::open(name).map_err(|e| anyhow!("{name}: {e}"))?,
            )),
        };
        Ok(Input {
            name: name.to_string(),
            reader,
            line_num: 0,
            insensitive,
        })
    }

    /// Reads the line after `prev`, failing if it sorts before `prev`:
    /// comm's output is wrong for unsorted input.
    fn next(&mut self, prev: Option<&Line>) -> Result<Option<Line>> {
        let mut text = vec![];
        let bytes = self
            .reader
            .read_until(b'\n', &mut text)
            .map_err(|e| anyhow!("{}: {e}", self.name))?;
        if bytes == 0 {
            return Ok(None);
        }
        self.line_num += 1;

        // Remove the line ending, \n or \r\n
        if text.last() == Some(&b'\n') {
            text.pop();
            if text.last() == Some(&b'\r') {
                text.pop();
            }
        }

        let folded = self.insensitive.then(|| fold_case(&text));
        let line = Line { text, folded };

        if let Some(prev) = prev {
            if line.key() < prev.key() {
                bail!(
                    "{}: line {} is not in sorted order; \
                    sort the input with `LC_ALL=C sort{}`",
                    self.name,
                    self.line_num,
                    if self.insensitive { " -f" } else { "" },
                );
            }
        }

        Ok(Some(line))
    }
}

// --------------------------------------------------
/// Runs commr, printing any error, and returns the exit code
pub fn run(args: Args) -> ExitCode {
    match compare(args) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away (e.g., `commr ... | head`): stop quietly.
        Err(e) if is_broken_pipe(&e) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

// --------------------------------------------------
fn compare(args: Args) -> Result<()> {
    if args.file1 == "-" && args.file2 == "-" {
        bail!(r#"Both input files cannot be STDIN ("-")"#);
    }

    // Like `wc`, show all columns unless some are chosen.
    let mut show = [args.show_col1, args.show_col2, args.show_col3];
    if !show.iter().any(|&s| s) {
        show = [true; 3];
    }
    let layout = Layout {
        show,
        delimiter: args.delimiter.into_bytes(),
    };

    let mut input1 = Input::open(&args.file1, args.insensitive)?;
    let mut input2 = Input::open(&args.file2, args.insensitive)?;
    let mut out = BufWriter::new(io::stdout().lock());

    let mut line1 = input1.next(None)?;
    let mut line2 = input2.next(None)?;

    loop {
        let col = match (&line1, &line2) {
            (None, None) => break,
            (Some(_), None) => Column::One,
            (None, Some(_)) => Column::Two,
            (Some(l1), Some(l2)) => match l1.key().cmp(l2.key()) {
                Ordering::Less => Column::One,
                Ordering::Greater => Column::Two,
                Ordering::Equal => Column::Three,
            },
        };

        // A common line is printed as it appears in file 1, as comm does.
        if col == Column::Two {
            let l2 = line2.take().expect("line 2");
            layout.write(&mut out, col, &l2.text)?;
            line2 = input2.next(Some(&l2))?;
        } else {
            let l1 = line1.take().expect("line 1");
            layout.write(&mut out, col, &l1.text)?;
            line1 = input1.next(Some(&l1))?;
            if col == Column::Three {
                let l2 = line2.take().expect("line 2");
                line2 = input2.next(Some(&l2))?;
            }
        }
    }

    out.flush()?;
    Ok(())
}

// --------------------------------------------------
/// Lowercases a line for --insensitive: all of Unicode if the line is
/// UTF-8, otherwise only ASCII letters.
fn fold_case(text: &[u8]) -> Vec<u8> {
    match std::str::from_utf8(text) {
        Ok(s) => s.to_lowercase().into_bytes(),
        Err(_) => text.to_ascii_lowercase(),
    }
}

// --------------------------------------------------
fn is_broken_pipe(e: &anyhow::Error) -> bool {
    e.downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
}

// --------------------------------------------------
#[cfg(test)]
mod unit_tests {
    use super::{fold_case, Column, Layout};

    fn write(show: [bool; 3], col: Column, text: &str) -> String {
        let layout = Layout {
            show,
            delimiter: b"|".to_vec(),
        };
        let mut out = vec![];
        layout.write(&mut out, col, text.as_bytes()).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn test_layout() {
        let all = [true; 3];
        assert_eq!(write(all, Column::One, "a"), "a\n");
        assert_eq!(write(all, Column::Two, "b"), "|b\n");
        assert_eq!(write(all, Column::Three, "c"), "||c\n");

        // Hidden columns print nothing and do not indent the others.
        let no_one = [false, true, true];
        assert_eq!(write(no_one, Column::One, "a"), "");
        assert_eq!(write(no_one, Column::Two, "b"), "b\n");
        assert_eq!(write(no_one, Column::Three, "c"), "|c\n");

        let only_three = [false, false, true];
        assert_eq!(write(only_three, Column::Three, "c"), "c\n");
        assert_eq!(write([true, false, true], Column::Three, "c"), "|c\n");
    }

    #[test]
    fn test_fold_case() {
        assert_eq!(fold_case(b"ABC"), b"abc");
        assert_eq!(fold_case("ÉCOLE".as_bytes()), "école".as_bytes());
        assert_eq!(fold_case(b"B\xe9"), b"b\xe9");
    }
}
