# C++ error: incompatible pointer

[Documentation](../README.md) · C++ errors

**The pointer type is wrong.**

## The message contains

```
incompatible pointer
```

## How to fix it

Check `*` and `&`. C++ needs a cast from `void*`: <code>static_cast&lt;int*&gt;(malloc(n))</code>.

## The same advice applies to

- `invalid conversion`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
