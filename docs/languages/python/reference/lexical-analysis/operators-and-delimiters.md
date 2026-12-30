# Lexical analysis: Operators and delimiters

The following grammar defines `operator` and `delimiter` tokens,
that is, the generic `token.OP` token type.
A `list of these tokens and their names`
is also available in the `token` module documentation.

   :group: python-grammar

   OP:
      | assignment_operator
      | bitwise_operator
      | comparison_operator
      | enclosing_delimiter
      | other_delimiter
      | arithmetic_operator
      | "..."
      | other_op

   assignment_operator:   "+=" | "-=" | "*=" | "**=" | "/="  | "//=" | "%=" |
                          "&=" | "|=" | "^=" | "<<=" | ">>=" | "@="  | ":="
   bitwise_operator:      "&"  | "|"  | "^"  | "~"   | "<<"  | ">>"
   comparison_operator:   "<=" | ">=" | "<"  | ">"   | "=="  | "!="
   enclosing_delimiter:   "("  | ")"  | "["  | "]"   | "{"   | "}"
   other_delimiter:       ","  | ":"  | "!"  | ";"   | "="   | "->"
   arithmetic_operator:   "+"  | "-"  | "**" | "*"   | "//"  | "/"   | "%"
   other_op:              "."  | "@"  | "??"

**Note:**

   Generally, *operators* are used to combine `expressions`,
   while *delimiters* serve other purposes.
   However, there is no clear, formal distinction between the two categories.

   Some tokens can serve as either operators or delimiters, depending on usage.
   For example, `*` is both the multiplication operator and a delimiter used
   for sequence unpacking, and `@` is both the matrix multiplication
   operator and a delimiter that introduces decorators.

   For some tokens, the distinction is unclear.
   For example, some people consider `.`, `(`, and `)` to be delimiters, while others
   see them as the `getattr` operator and the function call operator(s).

   Some of Python's operators, like `and`, `or`, and `not in`, use
   `keyword` tokens rather than "symbols" (operator tokens).

A sequence of three consecutive periods (`...`) has a special
meaning as an `Ellipsis` literal.

---
Source: Python documentation, https://docs.python.org/3/reference/lexical_analysis.html. Licence: PSF License 2, examples 0BSD.
