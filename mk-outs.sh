#!/usr/bin/env bash
# Writes the expected test outputs in tests/expected/ with the system
# `comm`, not commr, so the tests check commr against comm.
#
# commr's -1, -2, and -3 SHOW columns; comm's HIDE them. `out` takes
# commr's flags and runs comm with the opposite ones.

set -u
export LC_ALL=C

F1="tests/inputs/file1.txt"
F2="tests/inputs/file2.txt"
EMPTY="tests/inputs/empty.txt"
BLANK="tests/inputs/blank.txt"
C1="tests/inputs/cities1_sorted.txt"
C2="tests/inputs/cities2_upper_sorted.txt"
LATIN1="tests/inputs/latin1.txt"
OUTDIR="tests/expected"

[[ ! -d "$OUTDIR" ]] && mkdir -p "$OUTDIR"

# Usage: out OUTFILE [-i] [-123] FILE1 FILE2
out() {
    local outfile=$1; shift
    local args=()
    for arg in "$@"; do
        if [[ $arg =~ ^-[123]+$ ]]; then
            # Hide the columns that were not chosen; -123 shows all.
            local hide
            hide=$(echo 123 | tr -d "${arg#-}")
            [[ -n $hide ]] && args+=("-$hide")
        else
            args+=("$arg")
        fi
    done
    comm "${args[@]}" > "$OUTDIR/$outfile"
}

out empty_empty.out          $EMPTY $EMPTY
out file1_empty.out          $F1    $EMPTY
out empty_file2.out          $EMPTY $F2
out file1_file1.out          $F1    $F1
out file1_file2.out          $F1    $F2

out blank_file1.out          $BLANK $F1
out file1_blank.out          $F1    $BLANK
out file1_blank.1.out    -1  $F1    $BLANK
out file1_blank.2.out    -2  $F1    $BLANK
out file1_blank.3.out    -3  $F1    $BLANK

for COLS in 1 2 3 12 23 13 123; do
    out file1_file2.$COLS.out   -$COLS    $F1 $F2
    out file1_file2.$COLS.i.out -i -$COLS $F1 $F2
done

# comm has no --output-delimiter on macOS; the inputs have no tabs.
comm $F1 $F2 | tr '\t' : > $OUTDIR/file1_file2.delim.out

# Mixed case: -i prints the lines as they are, not lowercased.
out cities.out               $C1    $C2
out cities.i.out         -i  $C1    $C2

# Not UTF-8
out latin1_file2.out         $LATIN1 $F2
