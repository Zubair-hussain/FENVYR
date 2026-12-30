# tokenize --- Tokenizer for Python source: Tokenizing input

The primary entry point is a `generator`:

**`tokenize(readline)`**

   The `.tokenize` generator requires one argument, *readline*, which
   must be a callable object which provides the same interface as the
   `io.IOBase.readline` method of file objects.  Each call to the
   function should return one line of input as bytes.

   The generator produces `TokenInfo` objects.

   Changed in version 3.1
      Changed to yield `TokenInfo` objects instead of plain tuples.

   `.tokenize` determines the source encoding of the file by looking for a
   UTF-8 BOM or encoding cookie, according to `263`.

**`generate_tokens(readline)`**

   Tokenize a source reading unicode strings instead of bytes.

   Like `.tokenize`, the *readline* argument is a callable returning
   a single line of input. However, `generate_tokens` expects *readline*
   to return a str object rather than bytes.

   The result is an iterator yielding `TokenInfo` objects, exactly like
   `.tokenize`. It does not yield an `token.ENCODING` token.

**`TokenInfo(type, string, start, end, line)`**

   A `named tuple` describing a token. It has five fields and an
   additional `exact_type` property.

   New in version 3.1

   **`type`**

      An integer identifying the token type, as defined by the constants in
      `token`, such as `token.NAME` and `token.STRING`.
      Operators and delimiters have type `token.OP`; use
      `exact_type` for their specific token type.

   **`string`**

      The token text as a `str`.
      For `token.STRING` tokens, this includes the quotes, any prefix,
      and escape sequences, without evaluating them.

      For an `token.ENCODING` token, this is the encoding name.
      Tokens inserted without corresponding source text can have an empty
      string. In `token.FSTRING_MIDDLE` and
      `token.TSTRING_MIDDLE` tokens, doubled braces are replaced by
      single braces.

   **`start`**

      A 2-tuple `(srow, scol)` of ints specifying the inclusive start
      position of the token in the source. Rows are numbered from 1 and
      columns from 0. Columns count Unicode code points; a tab counts as
      one column, without expanding it to a tab stop.

      For an `token.ENCODING` token, this is `(0, 0)`.

   **`end`**

      A 2-tuple `(erow, ecol)` of ints specifying the exclusive end
      position of the token. Rows are numbered from 1 and columns from 0.
      For a token spanning multiple lines, *erow* is the final row and
      *ecol* is the column on that row.

      For example, the name `spam` at the beginning of the first line
      has `start` equal to `(1, 0)` and `end` equal to `(1, 4)`.

      For an `token.ENCODING` token, this is `(0, 0)`.
      A `token.NEWLINE` or `token.NL` token inserted at the end
      of input without a final newline can have an end column one beyond
      the source text.

   **`line`**

      A `str` containing the full source line on which
      the token was found, including surrounding text and the line terminator
      if present. For a token spanning multiple lines, this can contain
      several source lines. It is empty for `token.ENCODING` and
      `token.ENDMARKER` tokens.

   **`exact_type`**

      An integer identifying the specific operator type for
      `token.OP` tokens, as defined by the constants in `token`.
      For all other token types, this equals `type`.
      For example, a `+` token has `type` equal to `token.OP`
      and `exact_type` equal to `token.PLUS`.

      New in version 3.3

All constants from the `token` module are also exported from
`tokenize`.

Another function is provided to reverse the tokenization process. This is
useful for creating tools that tokenize a script, modify the token stream, and
write back the modified script.

**`untokenize(iterable)`**

    Converts tokens back into Python source code.  The *iterable* must return
    sequences with at least two elements, the token type and the token string.
    Any additional sequence elements are ignored.

    The result is guaranteed to tokenize back to match the input so that the
    conversion is lossless and round-trips are assured.  The guarantee applies
    only to the token type and token string as the spacing between tokens
    (column positions) may change.

    It returns bytes, encoded using the `token.ENCODING` token, which
    is the first token sequence output by `.tokenize`. If there is no
    encoding token in the input, it returns a str instead.

`.tokenize` needs to detect the encoding of source files it tokenizes. The
function it uses to do this is available:

**`detect_encoding(readline)`**

    The `detect_encoding` function is used to detect the encoding that
    should be used to decode a Python source file. It requires one argument,
    readline, in the same way as the `.tokenize` generator.

    It will call readline a maximum of twice, and return the encoding used
    (as a string) and a list of any lines (not decoded from bytes) it has read
    in.

    It detects the encoding from the presence of a UTF-8 BOM or an encoding
    cookie as specified in `263`. If both a BOM and a cookie are present,
    but disagree, a `SyntaxError` will be raised. Note that if the BOM is found,
    `'utf-8-sig'` will be returned as an encoding.

    If no encoding is specified, then the default of `'utf-8'` will be
    returned.

    Use `.open` to open Python source files: it uses
    `detect_encoding` to detect the file encoding.

**`open(filename)`**

   Open a file in read only mode using the encoding detected by
   `detect_encoding`.

   New in version 3.2

**`TokenError`**

   Raised when either a docstring or expression that may be split over several
   lines is not completed anywhere in the file, for example:

```python
"""Beginning of
docstring
```

   or:

```python
[1,
 2,
 3
```

---
Source: Python documentation, https://docs.python.org/3/library/tokenize.html. Licence: PSF License 2, examples 0BSD.
