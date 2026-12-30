# Command-line Arguments: @path: load command-line flags from a path

If you specify `@path` on the command-line, then it will open `path` and read
command line options from it. These options are one per line; a blank line indicates
an empty option. The file can use Unix or Windows style line endings, and must be
encoded as UTF-8.

[the JSON chapter]: json.md

---
Source: The rustc book, https://doc.rust-lang.org/rustc/command-line-arguments.html. Licence: MIT or Apache-2.0.
