# Rust error: missing lifetime specifier

[Documentation](../README.md) · Rust errors

**A returned reference needs a lifetime.**

## The message contains

```
missing lifetime specifier
```

## How to fix it

Say which input it comes from: <code>fn f&lt;&#x27;a&gt;(x: &amp;&#x27;a str) -&gt; &amp;&#x27;a str</code>. Or return an owned value.

## The same advice applies to

- `E0106`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
