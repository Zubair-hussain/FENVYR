# Rust error: mismatched types

[Documentation](../README.md) · Rust errors

**The type is not what was expected.**

## The message contains

```
mismatched types
```

## How to fix it

Read &quot;expected X, found Y&quot;. Convert numbers with `as` or `try_into()`, `&str` to `String` with `.to_string()`. If it found `()`, remove the `;` after the last expression.

## The same advice applies to

- `E0308`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
