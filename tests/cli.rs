use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use rand::{distributions::Alphanumeric, Rng};
use std::fs;

const PRG: &str = "commr";
const EMPTY: &str = "tests/inputs/empty.txt";
const FILE1: &str = "tests/inputs/file1.txt";
const FILE2: &str = "tests/inputs/file2.txt";
const BLANK: &str = "tests/inputs/blank.txt";
const FILE3: &str = "tests/inputs/file3.txt";
const CITIES1: &str = "tests/inputs/cities1_sorted.txt";
const CITIES2: &str = "tests/inputs/cities2_upper_sorted.txt";

// --------------------------------------------------
#[test]
fn dies_no_args() -> Result<()> {
    Command::cargo_bin(PRG)?
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
    Ok(())
}

// --------------------------------------------------
fn gen_bad_file() -> String {
    loop {
        let filename: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(7)
            .map(char::from)
            .collect();

        if fs::metadata(&filename).is_err() {
            return filename;
        }
    }
}

// --------------------------------------------------
#[test]
fn dies_bad_file1() -> Result<()> {
    let bad = gen_bad_file();
    let expected = format!("{bad}: .* [(]os error 2[)]");
    Command::cargo_bin(PRG)?
        .args([&bad, FILE1])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(expected)?);
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_bad_file2() -> Result<()> {
    let bad = gen_bad_file();
    let expected = format!("{bad}: .* [(]os error 2[)]");
    Command::cargo_bin(PRG)?
        .args([FILE1, &bad])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(expected)?);
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_both_stdin() -> Result<()> {
    let expected = r#"Both input files cannot be STDIN ("-")"#;
    Command::cargo_bin(PRG)?
        .args(["-", "-"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected));
    Ok(())
}

// --------------------------------------------------
fn run(args: &[&str], expected_file: &str) -> Result<()> {
    let expected = fs::read(expected_file)?;
    let output = Command::cargo_bin(PRG)?.args(args).output().expect("fail");
    assert!(output.status.success());
    assert_same(&output.stdout, &expected);
    Ok(())
}

// --------------------------------------------------
// Compares as text when possible, for a readable diff, else as bytes
fn assert_same(actual: &[u8], expected: &[u8]) {
    match (std::str::from_utf8(actual), std::str::from_utf8(expected)) {
        (Ok(actual), Ok(expected)) => assert_eq!(actual, expected),
        _ => assert_eq!(actual, expected),
    }
}

// --------------------------------------------------
fn run_stdin(
    args: &[&str],
    input_file: &str,
    expected_file: &str,
) -> Result<()> {
    let input = fs::read_to_string(input_file)?;
    let expected = fs::read_to_string(expected_file)?;
    let output = Command::cargo_bin(PRG)?
        .args(args)
        .write_stdin(input)
        .output()
        .expect("fail");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn empty_empty() -> Result<()> {
    run(&[EMPTY, EMPTY], "tests/expected/empty_empty.out")
}

// --------------------------------------------------
#[test]
fn file1_empty() -> Result<()> {
    run(&[FILE1, EMPTY], "tests/expected/file1_empty.out")
}

// --------------------------------------------------
#[test]
fn empty_file2() -> Result<()> {
    run(&[EMPTY, FILE2], "tests/expected/empty_file2.out")
}

// --------------------------------------------------
#[test]
fn file1_file1() -> Result<()> {
    run(&[FILE1, FILE1], "tests/expected/file1_file1.out")
}

// --------------------------------------------------
#[test]
fn file1_file2() -> Result<()> {
    run(&[FILE1, FILE2], "tests/expected/file1_file2.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_1() -> Result<()> {
    run(&["-1", FILE1, FILE2], "tests/expected/file1_file2.1.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_2() -> Result<()> {
    run(&["-2", FILE1, FILE2], "tests/expected/file1_file2.2.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_3() -> Result<()> {
    run(&["-3", FILE1, FILE2], "tests/expected/file1_file2.3.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_1_2() -> Result<()> {
    run(&["-12", FILE1, FILE2], "tests/expected/file1_file2.12.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_2_3() -> Result<()> {
    run(&["-23", FILE1, FILE2], "tests/expected/file1_file2.23.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_1_3() -> Result<()> {
    run(&["-13", FILE1, FILE2], "tests/expected/file1_file2.13.out")
}

// --------------------------------------------------
#[test]
fn file1_file2_1_2_3() -> Result<()> {
    run(
        &["-123", FILE1, FILE2],
        "tests/expected/file1_file2.123.out",
    )
}

// --------------------------------------------------
// insensitive
// --------------------------------------------------
#[test]
fn file1_file2_1_i() -> Result<()> {
    run(
        &["-1", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.1.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_2_i() -> Result<()> {
    run(
        &["-2", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.2.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_3_i() -> Result<()> {
    run(
        &["-3", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.3.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_1_2_i() -> Result<()> {
    run(
        &["-12", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.12.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_2_3_i() -> Result<()> {
    run(
        &["-23", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.23.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_1_3_i() -> Result<()> {
    run(
        &["-13", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.13.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_1_2_3_i() -> Result<()> {
    run(
        &["-123", "-i", FILE1, FILE2],
        "tests/expected/file1_file2.123.i.out",
    )
}

// --------------------------------------------------
#[test]
fn stdin_file1() -> Result<()> {
    run_stdin(
        &["-123", "-i", "-", FILE2],
        FILE1,
        "tests/expected/file1_file2.123.i.out",
    )
}

// --------------------------------------------------
#[test]
fn stdin_file2() -> Result<()> {
    run_stdin(
        &["-123", "-i", FILE1, "-"],
        FILE2,
        "tests/expected/file1_file2.123.i.out",
    )
}

// --------------------------------------------------
#[test]
fn file1_file2_delim() -> Result<()> {
    run(
        &[FILE1, FILE2, "-d", ":"],
        "tests/expected/file1_file2.delim.out",
    )
}

// --------------------------------------------------
#[test]
fn blank_file1() -> Result<()> {
    run(&[BLANK, FILE1], "tests/expected/blank_file1.out")
}

// --------------------------------------------------
#[test]
fn file1_blank() -> Result<()> {
    run(&[FILE1, BLANK], "tests/expected/file1_blank.out")
}

// --------------------------------------------------
#[test]
fn file1_blank_1() -> Result<()> {
    run(&[FILE1, BLANK, "-1"], "tests/expected/file1_blank.1.out")
}

// --------------------------------------------------
#[test]
fn file1_blank_2() -> Result<()> {
    run(&[FILE1, BLANK, "-2"], "tests/expected/file1_blank.2.out")
}

// --------------------------------------------------
#[test]
fn file1_blank_3() -> Result<()> {
    run(&[FILE1, BLANK, "-3"], "tests/expected/file1_blank.3.out")
}

// --------------------------------------------------
// Mixed case: -i matches regardless of case but prints the lines as they
// are, with common lines as they appear in file 1.
#[test]
fn cities() -> Result<()> {
    run(&[CITIES1, CITIES2], "tests/expected/cities.out")
}

// --------------------------------------------------
#[test]
fn cities_i() -> Result<()> {
    run(&["-i", CITIES1, CITIES2], "tests/expected/cities.i.out")
}

// --------------------------------------------------
// A line that is not UTF-8 is compared as bytes, not treated as the end
// of the file.
#[test]
fn not_utf8() -> Result<()> {
    run(
        &["tests/inputs/latin1.txt", FILE2],
        "tests/expected/latin1_file2.out",
    )
}

// --------------------------------------------------
#[test]
fn dies_directory() -> Result<()> {
    for args in [[FILE1, "tests"], ["tests", FILE1]] {
        Command::cargo_bin(PRG)?
            .args(args)
            .assert()
            .failure()
            .stderr(predicate::str::starts_with("tests: "));
    }
    Ok(())
}

// --------------------------------------------------
// Unsorted input stops with an error naming the file and line.
#[test]
fn dies_unsorted() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args([FILE1, "-"])
        .write_stdin("b\na\n")
        .assert()
        .failure()
        .stderr(
            "-: line 2 is not in sorted order; \
            sort the input with `LC_ALL=C sort`\n",
        );
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_unsorted_insensitive() -> Result<()> {
    // Sorted with case, but not without it
    Command::cargo_bin(PRG)?
        .args(["-i", FILE1, "-"])
        .write_stdin("B\na\n")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "-: line 2 is not in sorted order; \
            sort the input with `LC_ALL=C sort -f`",
        ));

    // The unsorted city files
    Command::cargo_bin(PRG)?
        .args([FILE1, "tests/inputs/cities2_upper.txt"])
        .assert()
        .failure()
        .stderr(predicate::str::starts_with(
            "tests/inputs/cities2_upper.txt: line 2 is not in sorted order",
        ));
    Ok(())
}

// --------------------------------------------------
fn run_input(args: &[&str], input: &str, expected: &str) -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(args)
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected.to_string());
    Ok(())
}

// --------------------------------------------------
#[test]
fn duplicates() -> Result<()> {
    // Repeated lines pair up one at a time, as in comm.
    // file3.txt is a, b, b, c, d.
    run_input(
        &[FILE3, "-"],
        "a\na\nb\nc\nc\n",
        "\t\ta\n\ta\n\t\tb\nb\n\t\tc\n\tc\nd\n",
    )
}

// --------------------------------------------------
#[test]
fn crlf_and_no_final_newline() -> Result<()> {
    // \r\n is a line ending, like \n; the last line needs no newline.
    run_input(&["-", FILE1], "a\r\nb\r\nz", "\t\ta\n\t\tb\n\tc\n\td\nz\n")
}

// --------------------------------------------------
// Output to a closed pipe (e.g., `commr ... | head -1`) stops quietly
// with success instead of panicking.
#[test]
fn stops_quietly_on_broken_pipe() -> Result<()> {
    use std::io::{BufRead, BufReader};
    use std::process::{Command as StdCommand, Stdio};

    let dir =
        std::env::temp_dir().join(format!("commr-pipe-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let big = dir.join("big.txt");
    let mut lines: Vec<String> =
        (0..200_000).map(|n| format!("{n:07}")).collect();
    lines.sort();
    fs::write(&big, lines.join("\n") + "\n")?;

    let mut child = StdCommand::new(assert_cmd::cargo::cargo_bin(PRG))
        .args([big.to_str().unwrap(), EMPTY])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut first = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut first)?;
    // The reader is dropped here, closing the pipe.
    let output = child.wait_with_output()?;
    fs::remove_dir_all(&dir)?;

    assert_eq!(first, "0000000\n");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stderr)?, "");
    Ok(())
}
