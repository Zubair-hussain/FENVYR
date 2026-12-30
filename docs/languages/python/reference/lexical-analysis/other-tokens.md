# Lexical analysis: Other tokens

Besides `token.NEWLINE`, `token.INDENT` and `token.DEDENT`,
the following categories of tokens exist:
*identifiers* and *keywords* (`token.NAME`), *literals* (such as
`token.NUMBER` and `token.STRING`), and other symbols
(*operators* and *delimiters*, `token.OP`).
Whitespace characters (other than logical line terminators, discussed earlier)
are not tokens, but serve to delimit tokens.
Where ambiguity exists, a token comprises the longest possible string that
forms a legal token, when read from left to right.

---
Source: Python documentation, https://docs.python.org/3/reference/lexical_analysis.html. Licence: PSF License 2, examples 0BSD.
