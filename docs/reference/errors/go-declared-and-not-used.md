# Go error: declared and not used

[Documentation](../README.md) · Go errors

**A variable is never used.**

## The message contains

```
declared and not used
```

## How to fix it

First check whether a later line was meant to use this variable: that is a common cause, and the right fix is to use it there. Delete it only if nothing needs it. To ignore a result, assign it to `_`.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
