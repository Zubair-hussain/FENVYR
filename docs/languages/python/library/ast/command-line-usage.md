# ast --- Abstract syntax trees: Command-line usage

New in version 3.9

Changed in version 3.15
   The output is now syntax highlighted by default. This can be
   `controlled using environment variables`.

The `ast` module can be executed as a script from the command line.
It is as simple as:

```sh
python -m ast [-m <mode>] [-a] [infile]
```

The following options are accepted:

**`-h, --help`**

   Show the help message and exit.

**`-m <mode>`**

            --mode <mode>

   Specify what kind of code must be compiled, like the *mode* argument
   in `parse`.

**`--no-type-comments`**

   Don't parse type comments.

**`-a, --include-attributes`**

   Include attributes such as line numbers and column offsets.

**`-i <indent>`**

            --indent <indent>

   Indentation of nodes in AST (number of spaces).

**`--feature-version <version>`**

   Python version in the format 3.x (for example, 3.10). Defaults to the
   current version of the interpreter.

   New in version 3.14

**`-O <level>`**

            --optimize <level>

   Optimization level for parser. Defaults to no optimization.

   New in version 3.14

**`--show-empty`**

   Show empty lists and fields that are `None`. Defaults to not showing empty
   objects.

   New in version 3.14

If `infile` is specified its contents are parsed to AST and dumped
to stdout.  Otherwise, the content is read from stdin.

**See also:**

    [Green Tree Snakes](https://greentreesnakes.readthedocs.io/), an external
    documentation resource, has good details on working with Python ASTs.

    [ASTTokens](https://asttokens.readthedocs.io/en/latest/user-guide.html)
    annotates Python ASTs with the positions of tokens and text in the source
    code that generated them. This is helpful for tools that make source code
    transformations.

    [leoAst.py](https://leo-editor.github.io/leo-editor/appendices.html#leoast-py)
    unifies the
    token-based and parse-tree-based views of python programs by inserting
    two-way links between tokens and ast nodes.

    [LibCST](https://libcst.readthedocs.io/) parses code as a Concrete Syntax
    Tree that looks like an ast tree and keeps all formatting details. It's
    useful for building automated refactoring (codemod) applications and
    linters.

    [Parso](https://parso.readthedocs.io) is a Python parser that supports
    error recovery and round-trip parsing for different Python versions (in
    multiple Python versions). Parso is also able to list multiple syntax errors
    in your Python file.

---
Source: Python documentation, https://docs.python.org/3/library/ast.html. Licence: PSF License 2, examples 0BSD.
