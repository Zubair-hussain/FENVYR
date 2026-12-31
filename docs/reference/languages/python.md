# Python support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.py, .pyi`

## Finding errors

With Python 3, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

## Audit rules

- [P001: Runs text as code](../audit/p001-runs-text-as-code.md) (high)
- [P002: Shell command](../audit/p002-shell-command.md) (high)
- [P003: Loading this data can run code](../audit/p003-loading-this-data-can-run-code.md) (high)
- [P004: yaml.load can run code](../audit/p004-yaml-load-can-run-code.md) (high)
- [P005: TLS certificate checks are turned off](../audit/p005-tls-certificate-checks-are-turned-off.md) (high)
- [P006: Web app runs in debug mode](../audit/p006-web-app-runs-in-debug-mode.md) (medium)
- [P007: Bare except hides every error](../audit/p007-bare-except-hides-every-error.md) (low)
- [P008: random used for something secret](../audit/p008-random-used-for-something-secret.md) (medium)
- [P009: Archive can write outside the folder](../audit/p009-archive-can-write-outside-the-folder.md) (medium)
- [P010: Default value is shared between calls](../audit/p010-default-value-is-shared-between-calls.md) (medium)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md) (high)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md) (medium)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md) (medium)
