# Go support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.go`

## Finding errors

With go, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

## Audit rules

- [G001: Error is thrown away](../audit/g001-error-is-thrown-away.md) (medium)
- [G002: TLS certificate checks are turned off](../audit/g002-tls-certificate-checks-are-turned-off.md) (high)
- [G003: Shell command from a variable](../audit/g003-shell-command-from-a-variable.md) (high)
- [G004: math/rand is predictable](../audit/g004-math-rand-is-predictable.md) (medium)
- [G005: HTTP server without timeouts](../audit/g005-http-server-without-timeouts.md) (medium)
- [G006: Marks text as safe HTML](../audit/g006-marks-text-as-safe-html.md) (medium)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md) (high)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md) (medium)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md) (medium)
