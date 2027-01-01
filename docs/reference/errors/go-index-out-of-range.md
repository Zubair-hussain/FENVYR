# Go error: index out of range

[Documentation](../README.md) · Go errors

**Index past the end of a slice.**

## The message contains

```
index out of range
```

## How to fix it

Check `len(s)` first. Loops should use <code>i &lt; len(s)</code>.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
