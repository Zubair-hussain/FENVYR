# ClangFormatStyleOptions: Configuring Style with clang-format

`clang-format` supports two ways to provide custom style options:
directly specify style configuration in the `-style=` command line option or
use `-style=file` and put style configuration in the `.clang-format` or
`_clang-format` file in the project directory.

When using `-style=file`, `clang-format` for each input file will
try to find the `.clang-format` file located in the closest parent directory
of the input file. When the standard input is used, the search is started from
the current directory.

When using `-style=file:<format_file_path>`, `clang-format` for
each input file will use the format file located at `<format_file_path>`.
The path may be absolute or relative to the working directory.

The `.clang-format` file uses YAML format:

```yaml
key1: value1
key2: value2
# A comment.
...
```

The configuration file can consist of several sections each having different
`Language:` parameter denoting the programming language this section of the
configuration is targeted at. See the description of the **Language** option
below for the list of supported languages. The first section may have no
language set, it will set the default style options for all languages.
Configuration sections for specific language will override options set in the
default section.

When `clang-format` formats a file, it auto-detects the language using
the file name. When formatting standard input or a file that doesn't have the
extension corresponding to its language, `-assume-filename=` option can be
used to override the file name `clang-format` uses to detect the
language.

An example of a configuration file for multiple languages:

```yaml
---
# We'll use defaults from the LLVM style, but with 4 columns indentation.
BasedOnStyle: LLVM
IndentWidth: 4
---
Language: Cpp
# Force pointers to the type for C++.
DerivePointerAlignment: false
PointerAlignment: Left
---
Language: JavaScript
# Use 100 columns for JS.
ColumnLimit: 100
---
Language: Proto
# Don't format .proto files.
DisableFormat: true
---
Language: CSharp
# Use 100 columns for C#.
ColumnLimit: 100
...
```

An easy way to get a valid `.clang-format` file containing all configuration
options of a certain predefined style is:

```console
clang-format -style=llvm -dump-config > .clang-format
```

When specifying configuration in the `-style=` option, the same configuration
is applied for all input files. The format of the configuration is:

```console
-style='{key1: value1, key2: value2, ...}'
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangFormatStyleOptions.html. Licence: Apache-2.0 with LLVM exceptions.
