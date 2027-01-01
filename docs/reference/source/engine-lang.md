# engine/src/lang.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Language detection and one small lexer shared by every feature.  The lexer only answers one question: is this byte code, comment or string? That is enough to stop the audit from flagging text inside comments, and to find unbalanced brackets, without needing a full parser per language.

## Functions

- [`from_path`](../source/engine-lang-from-path.md) 
- [`name`](../source/engine-lang-name.md) 
- [`is_js`](../source/engine-lang-is-js.md) 
- [`is_code`](../source/engine-lang-is-code.md) A programming language, as opposed to data, markup or prose.
- [`brackets_must_balance`](../source/engine-lang-brackets-must-balance.md) Languages where every bracket in code must be closed. JSX text, shell `case x)` and PHP&#x27;s embedded HTML would all give…
- [`names`](../source/engine-lang-names.md) The code with letters of every language left in, for finding names. Lines stay the same.
- [`mask`](../source/engine-lang-mask.md) Source with everything except the wanted kinds blanked out. Offsets and line numbers stay identical to the original…
- [`lex`](../source/engine-lang-lex.md) 
- [`regex_may_start`](../source/engine-lang-regex-may-start.md) 
- [`regex_end`](../source/engine-lang-regex-end.md) 
- [`memchr`](../source/engine-lang-memchr.md) 
- [`find`](../source/engine-lang-find.md) 
- [`bracket_error`](../source/engine-lang-bracket-error.md) First bracket problem in the file: (byte offset, message).
- [`line_of`](../source/engine-lang-line-of.md) 
- [`code`](../source/engine-lang-code.md) 
- [`ok`](../source/engine-lang-ok.md) 

[engine/src/lang.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)
