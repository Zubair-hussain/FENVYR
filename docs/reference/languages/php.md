# PHP support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.php`

## Finding errors

There is no compiler check for these files.

## Audit rules

- [H001: Runs text as code or a command](../audit/h001-runs-text-as-code-or-a-command.md) (high)
- [H002: Request data printed without escaping](../audit/h002-request-data-printed-without-escaping.md) (high)
- [H003: File path from request data](../audit/h003-file-path-from-request-data.md) (high)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md) (high)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md) (medium)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md) (medium)
