# Lint Levels: force-warn

'force-warn' is a special lint level. It's the same as 'warn' in that a lint
at this level will produce a warning, but unlike the 'warn' level, the
'force-warn' level cannot be overridden. If a lint is set to 'force-warn', it
is guaranteed to warn: no more, no less. This is true even if the overall lint
level is capped via cap-lints.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/lints/levels.html. Licence: MIT or Apache-2.0.
