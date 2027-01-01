# TypeScript support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.ts, .mts, .cts`

## Finding errors

With Node.js, with typescript in the project&#x27;s node_modules, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

The compiler checks for C, C++, Java and TypeScript types are written and their output parsers are tested, but they have not been run against the real compilers yet.

## Audit rules

- [J001: Runs text as code](../audit/j001-runs-text-as-code.md) (high)
- [J002: React inserts raw HTML](../audit/j002-react-inserts-raw-html.md) (high)
- [J003: Raw HTML written to the page](../audit/j003-raw-html-written-to-the-page.md) (high)
- [J004: Shell command from a variable](../audit/j004-shell-command-from-a-variable.md) (high)
- [J005: Math.random used for something secret](../audit/j005-math-random-used-for-something-secret.md) (medium)
- [J006: postMessage sent to any site](../audit/j006-postmessage-sent-to-any-site.md) (medium)
- [J007: TLS certificate checks are turned off](../audit/j007-tls-certificate-checks-are-turned-off.md) (high)
- [J008: Login token kept in localStorage](../audit/j008-login-token-kept-in-localstorage.md) (medium)
- [J009: Link opens a new tab without rel](../audit/j009-link-opens-a-new-tab-without-rel.md) (low)
- [J010: `any` switches type checking off](../audit/j010-any-switches-type-checking-off.md) (low)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md) (high)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md) (medium)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md) (medium)
