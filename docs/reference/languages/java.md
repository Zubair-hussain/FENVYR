# Java support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.java`

## Finding errors

With javac, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

The compiler checks for C, C++, Java and TypeScript types are written and their output parsers are tested, but they have not been run against the real compilers yet.

## Audit rules

- [V001: Shell command from a variable](../audit/v001-shell-command-from-a-variable.md) (high)
- [V002: Loading this data can run code](../audit/v002-loading-this-data-can-run-code.md) (high)
- [V003: Empty catch hides the error](../audit/v003-empty-catch-hides-the-error.md) (low)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md) (high)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md) (medium)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md) (medium)
