# line-diff-stat

A small Rust command line tool for comparing two text files. It reports how many lines were added and removed, and how many lines stayed the same. The comparison is line based, so a changed line counts as one removal plus one addition.

## Quick start

Build the binary and compare two files:

```sh
cargo build --release
target/release/dstat old.sql new.sql
```

You can also run it directly with Cargo:

```sh
cargo run -- old.sql new.sql
```

The two file arguments are required. Paths are read as UTF-8 text.

## Arguments and exit codes

| Name | Kind | Required | Description |
| --- | --- | --- | --- |
| old-file | positional | yes | The older or left hand file. |
| new-file | positional | yes | The newer or right hand file. |

There are no environment variables or extra flags.

| Exit code | Meaning |
| --- | --- |
| 0 | The files were read and compared. |
| 1 | A file could not be read. |
| 2 | The command did not receive exactly two paths. |

## Sample input

`old.sql`:

```sql
CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT);
INSERT INTO notes (body) VALUES ('first');
```

`new.sql`:

```sql
CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT);
INSERT INTO notes (body) VALUES ('first');
INSERT INTO notes (body) VALUES ('second');
```

## Sample output

```text
+1 -0 (unchanged 2)
```

The numbers are line counts, not byte counts. The unchanged count is the size of the longest common line sequence. This means moved blocks can be reported as unchanged when their relative order is preserved.

## Running tests

```sh
cargo test
```

The tests cover identical files, inserted lines, removed lines, changed lines, empty paths, and unreadable files.

## Notes and limits

- Only UTF-8 text files are supported.
- The tool compares lines exactly; whitespace changes count as changes.
- Large files use memory for the line list and one dynamic programming row.
- This is a learning project, so the CLI stays intentionally small.
