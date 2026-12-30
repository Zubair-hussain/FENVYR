# Tokens: Reserved tokens

Several token forms are reserved for future use or to avoid confusion. It is an error for the source input to match one of these forms.

```grammar
RESERVED_TOKEN ->
      RESERVED_GUARDED_STRING_LITERAL
    | RESERVED_POUNDS
    | RESERVED_RAW_IDENTIFIER
    | RESERVED_RAW_LIFETIME
    | RESERVED_TOKEN_DOUBLE_QUOTE
    | RESERVED_TOKEN_LIFETIME
    | RESERVED_TOKEN_POUND
    | RESERVED_TOKEN_SINGLE_QUOTE
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/tokens.html. Licence: MIT or Apache-2.0.
