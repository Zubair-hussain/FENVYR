# Audit rules: Fenvyr documentation

[Documentation](../README.md) · Documentation

Every rule of the /sightaud audit, by rule, language and weakness.

## Audit rules

- [C001: gets() cannot limit how much it reads](../audit/c001-gets-cannot-limit-how-much-it-reads.md)
- [C002: Copy with no size limit](../audit/c002-copy-with-no-size-limit.md)
- [C003: Format string comes from a variable](../audit/c003-format-string-comes-from-a-variable.md)
- [C004: Runs a shell command](../audit/c004-runs-a-shell-command.md)
- [C005: scanf %s has no width limit](../audit/c005-scanf-s-has-no-width-limit.md)
- [C006: realloc result overwrites the only pointer](../audit/c006-realloc-result-overwrites-the-only-pointer.md)
- [C007: rand() is predictable](../audit/c007-rand-is-predictable.md)
- [C008: Predictable temporary file name](../audit/c008-predictable-temporary-file-name.md)
- [C009: Allocation size may overflow](../audit/c009-allocation-size-may-overflow.md)
- [R001: unsafe block](../audit/r001-unsafe-block.md)
- [R002: unwrap() ends the program on failure](../audit/r002-unwrap-ends-the-program-on-failure.md)
- [R003: transmute reinterprets memory](../audit/r003-transmute-reinterprets-memory.md)
- [R004: Uninitialised or zeroed memory](../audit/r004-uninitialised-or-zeroed-memory.md)
- [R005: Shell command built with format!](../audit/r005-shell-command-built-with-format.md)
- [R006: todo!() or unimplemented!() left in code](../audit/r006-todo-or-unimplemented-left-in-code.md)
- [G001: Error is thrown away](../audit/g001-error-is-thrown-away.md)
- [G002: TLS certificate checks are turned off](../audit/g002-tls-certificate-checks-are-turned-off.md)
- [G003: Shell command from a variable](../audit/g003-shell-command-from-a-variable.md)
- [G004: math/rand is predictable](../audit/g004-math-rand-is-predictable.md)
- [G005: HTTP server without timeouts](../audit/g005-http-server-without-timeouts.md)
- [G006: Marks text as safe HTML](../audit/g006-marks-text-as-safe-html.md)
- [J001: Runs text as code](../audit/j001-runs-text-as-code.md)
- [J002: React inserts raw HTML](../audit/j002-react-inserts-raw-html.md)
- [J003: Raw HTML written to the page](../audit/j003-raw-html-written-to-the-page.md)
- [J004: Shell command from a variable](../audit/j004-shell-command-from-a-variable.md)
- [J005: Math.random used for something secret](../audit/j005-math-random-used-for-something-secret.md)
- [J006: postMessage sent to any site](../audit/j006-postmessage-sent-to-any-site.md)
- [J007: TLS certificate checks are turned off](../audit/j007-tls-certificate-checks-are-turned-off.md)
- [J008: Login token kept in localStorage](../audit/j008-login-token-kept-in-localstorage.md)
- [J009: Link opens a new tab without rel](../audit/j009-link-opens-a-new-tab-without-rel.md)
- [J010: `any` switches type checking off](../audit/j010-any-switches-type-checking-off.md)
- [P001: Runs text as code](../audit/p001-runs-text-as-code.md)
- [P002: Shell command](../audit/p002-shell-command.md)
- [P003: Loading this data can run code](../audit/p003-loading-this-data-can-run-code.md)
- [P004: yaml.load can run code](../audit/p004-yaml-load-can-run-code.md)
- [P005: TLS certificate checks are turned off](../audit/p005-tls-certificate-checks-are-turned-off.md)
- [P006: Web app runs in debug mode](../audit/p006-web-app-runs-in-debug-mode.md)
- [P007: Bare except hides every error](../audit/p007-bare-except-hides-every-error.md)
- [P008: random used for something secret](../audit/p008-random-used-for-something-secret.md)
- [P009: Archive can write outside the folder](../audit/p009-archive-can-write-outside-the-folder.md)
- [P010: Default value is shared between calls](../audit/p010-default-value-is-shared-between-calls.md)
- [V001: Shell command from a variable](../audit/v001-shell-command-from-a-variable.md)
- [V002: Loading this data can run code](../audit/v002-loading-this-data-can-run-code.md)
- [V003: Empty catch hides the error](../audit/v003-empty-catch-hides-the-error.md)
- [H001: Runs text as code or a command](../audit/h001-runs-text-as-code-or-a-command.md)
- [H002: Request data printed without escaping](../audit/h002-request-data-printed-without-escaping.md)
- [H003: File path from request data](../audit/h003-file-path-from-request-data.md)
- [S001: Downloads a script and runs it](../audit/s001-downloads-a-script-and-runs-it.md)
- [S002: rm -rf on an unchecked variable](../audit/s002-rm-rf-on-an-unchecked-variable.md)
- [S003: Everyone can change these files](../audit/s003-everyone-can-change-these-files.md)
- [X001: SQL built by joining text](../audit/x001-sql-built-by-joining-text.md)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md)
- [X005: MD5 or SHA-1 is broken](../audit/x005-md5-or-sha-1-is-broken.md)
- [X006: Any website can call this API](../audit/x006-any-website-can-call-this-api.md)

## Audit rules for C

- [gets() cannot limit how much it reads in C](../audit/c001-in-c-c.md)
- [Copy with no size limit in C](../audit/c002-in-c-c.md)
- [Format string comes from a variable in C](../audit/c003-in-c-c.md)
- [Runs a shell command in C](../audit/c004-in-c-c.md)
- [scanf %s has no width limit in C](../audit/c005-in-c-c.md)
- [realloc result overwrites the only pointer in C](../audit/c006-in-c-c.md)
- [rand() is predictable in C](../audit/c007-in-c-c.md)
- [Predictable temporary file name in C](../audit/c008-in-c-c.md)
- [Allocation size may overflow in C](../audit/c009-in-c-c.md)
- [Private key in the project in C](../audit/x002-in-c-c.md)
- [Service key in the project in C](../audit/x003-in-c-c.md)
- [Password written in the code in C](../audit/x004-in-c-c.md)

## Audit rules for C++

- [gets() cannot limit how much it reads in C++](../audit/c001-in-c-cpp.md)
- [Copy with no size limit in C++](../audit/c002-in-c-cpp.md)
- [Format string comes from a variable in C++](../audit/c003-in-c-cpp.md)
- [Runs a shell command in C++](../audit/c004-in-c-cpp.md)
- [scanf %s has no width limit in C++](../audit/c005-in-c-cpp.md)
- [realloc result overwrites the only pointer in C++](../audit/c006-in-c-cpp.md)
- [rand() is predictable in C++](../audit/c007-in-c-cpp.md)
- [Predictable temporary file name in C++](../audit/c008-in-c-cpp.md)
- [Allocation size may overflow in C++](../audit/c009-in-c-cpp.md)
- [Private key in the project in C++](../audit/x002-in-c-cpp.md)
- [Service key in the project in C++](../audit/x003-in-c-cpp.md)
- [Password written in the code in C++](../audit/x004-in-c-cpp.md)

## Audit rules for JavaScript

- [Runs text as code in JavaScript](../audit/j001-in-javascript-javascript.md)
- [React inserts raw HTML in JavaScript](../audit/j002-in-javascript-javascript.md)
- [Raw HTML written to the page in JavaScript](../audit/j003-in-javascript-javascript.md)
- [Shell command from a variable in JavaScript](../audit/j004-in-javascript-javascript.md)
- [Math.random used for something secret in JavaScript](../audit/j005-in-javascript-javascript.md)
- [postMessage sent to any site in JavaScript](../audit/j006-in-javascript-javascript.md)
- [TLS certificate checks are turned off in JavaScript](../audit/j007-in-javascript-javascript.md)
- [Login token kept in localStorage in JavaScript](../audit/j008-in-javascript-javascript.md)
- [Link opens a new tab without rel in JavaScript](../audit/j009-in-javascript-javascript.md)
- [SQL built by joining text in JavaScript](../audit/x001-in-javascript-javascript.md)
- [Private key in the project in JavaScript](../audit/x002-in-javascript-javascript.md)
- [Service key in the project in JavaScript](../audit/x003-in-javascript-javascript.md)
- [Password written in the code in JavaScript](../audit/x004-in-javascript-javascript.md)
- [MD5 or SHA-1 is broken in JavaScript](../audit/x005-in-javascript-javascript.md)
- [Any website can call this API in JavaScript](../audit/x006-in-javascript-javascript.md)

## Audit rules for JSX

- [Runs text as code in JSX](../audit/j001-in-jsx-jsx.md)
- [React inserts raw HTML in JSX](../audit/j002-in-jsx-jsx.md)
- [Raw HTML written to the page in JSX](../audit/j003-in-jsx-jsx.md)
- [Shell command from a variable in JSX](../audit/j004-in-jsx-jsx.md)
- [Math.random used for something secret in JSX](../audit/j005-in-jsx-jsx.md)
- [postMessage sent to any site in JSX](../audit/j006-in-jsx-jsx.md)
- [TLS certificate checks are turned off in JSX](../audit/j007-in-jsx-jsx.md)
- [Login token kept in localStorage in JSX](../audit/j008-in-jsx-jsx.md)
- [Link opens a new tab without rel in JSX](../audit/j009-in-jsx-jsx.md)
- [SQL built by joining text in JSX](../audit/x001-in-jsx-jsx.md)
- [Private key in the project in JSX](../audit/x002-in-jsx-jsx.md)
- [Service key in the project in JSX](../audit/x003-in-jsx-jsx.md)
- [Password written in the code in JSX](../audit/x004-in-jsx-jsx.md)
- [MD5 or SHA-1 is broken in JSX](../audit/x005-in-jsx-jsx.md)
- [Any website can call this API in JSX](../audit/x006-in-jsx-jsx.md)

## Audit rules for TypeScript

- [Runs text as code in TypeScript](../audit/j001-in-typescript-typescript.md)
- [React inserts raw HTML in TypeScript](../audit/j002-in-typescript-typescript.md)
- [Raw HTML written to the page in TypeScript](../audit/j003-in-typescript-typescript.md)
- [Shell command from a variable in TypeScript](../audit/j004-in-typescript-typescript.md)
- [Math.random used for something secret in TypeScript](../audit/j005-in-typescript-typescript.md)
- [postMessage sent to any site in TypeScript](../audit/j006-in-typescript-typescript.md)
- [TLS certificate checks are turned off in TypeScript](../audit/j007-in-typescript-typescript.md)
- [Login token kept in localStorage in TypeScript](../audit/j008-in-typescript-typescript.md)
- [Link opens a new tab without rel in TypeScript](../audit/j009-in-typescript-typescript.md)
- [`any` switches type checking off in TypeScript](../audit/j010-in-typescript-typescript.md)
- [SQL built by joining text in TypeScript](../audit/x001-in-typescript-typescript.md)
- [Private key in the project in TypeScript](../audit/x002-in-typescript-typescript.md)
- [Service key in the project in TypeScript](../audit/x003-in-typescript-typescript.md)
- [Password written in the code in TypeScript](../audit/x004-in-typescript-typescript.md)
- [MD5 or SHA-1 is broken in TypeScript](../audit/x005-in-typescript-typescript.md)
- [Any website can call this API in TypeScript](../audit/x006-in-typescript-typescript.md)

## Audit rules for TSX

- [Runs text as code in TSX](../audit/j001-in-tsx-tsx.md)
- [React inserts raw HTML in TSX](../audit/j002-in-tsx-tsx.md)
- [Raw HTML written to the page in TSX](../audit/j003-in-tsx-tsx.md)
- [Shell command from a variable in TSX](../audit/j004-in-tsx-tsx.md)
- [Math.random used for something secret in TSX](../audit/j005-in-tsx-tsx.md)
- [postMessage sent to any site in TSX](../audit/j006-in-tsx-tsx.md)
- [TLS certificate checks are turned off in TSX](../audit/j007-in-tsx-tsx.md)
- [Login token kept in localStorage in TSX](../audit/j008-in-tsx-tsx.md)
- [Link opens a new tab without rel in TSX](../audit/j009-in-tsx-tsx.md)
- [`any` switches type checking off in TSX](../audit/j010-in-tsx-tsx.md)
- [SQL built by joining text in TSX](../audit/x001-in-tsx-tsx.md)
- [Private key in the project in TSX](../audit/x002-in-tsx-tsx.md)
- [Service key in the project in TSX](../audit/x003-in-tsx-tsx.md)
- [Password written in the code in TSX](../audit/x004-in-tsx-tsx.md)
- [MD5 or SHA-1 is broken in TSX](../audit/x005-in-tsx-tsx.md)
- [Any website can call this API in TSX](../audit/x006-in-tsx-tsx.md)

## Audit rules for Go

- [SQL built by joining text in Go](../audit/x001-in-go-go.md)
- [Private key in the project in Go](../audit/x002-in-go-go.md)
- [Service key in the project in Go](../audit/x003-in-go-go.md)
- [Password written in the code in Go](../audit/x004-in-go-go.md)
- [MD5 or SHA-1 is broken in Go](../audit/x005-in-go-go.md)
- [Any website can call this API in Go](../audit/x006-in-go-go.md)

## Audit rules for Python

- [SQL built by joining text in Python](../audit/x001-in-python-python.md)
- [Private key in the project in Python](../audit/x002-in-python-python.md)
- [Service key in the project in Python](../audit/x003-in-python-python.md)
- [Password written in the code in Python](../audit/x004-in-python-python.md)
- [MD5 or SHA-1 is broken in Python](../audit/x005-in-python-python.md)
- [Any website can call this API in Python](../audit/x006-in-python-python.md)

## Audit rules for Java

- [SQL built by joining text in Java](../audit/x001-in-java-java.md)
- [Private key in the project in Java](../audit/x002-in-java-java.md)
- [Service key in the project in Java](../audit/x003-in-java-java.md)
- [Password written in the code in Java](../audit/x004-in-java-java.md)
- [MD5 or SHA-1 is broken in Java](../audit/x005-in-java-java.md)
- [Any website can call this API in Java](../audit/x006-in-java-java.md)

## Audit rules for C#

- [SQL built by joining text in C#](../audit/x001-in-c-csharp.md)
- [Private key in the project in C#](../audit/x002-in-c-csharp.md)
- [Service key in the project in C#](../audit/x003-in-c-csharp.md)
- [Password written in the code in C#](../audit/x004-in-c-csharp.md)
- [MD5 or SHA-1 is broken in C#](../audit/x005-in-c-csharp.md)
- [Any website can call this API in C#](../audit/x006-in-c-csharp.md)

## Audit rules for Kotlin

- [SQL built by joining text in Kotlin](../audit/x001-in-kotlin-kotlin.md)
- [Private key in the project in Kotlin](../audit/x002-in-kotlin-kotlin.md)
- [Service key in the project in Kotlin](../audit/x003-in-kotlin-kotlin.md)
- [Password written in the code in Kotlin](../audit/x004-in-kotlin-kotlin.md)
- [MD5 or SHA-1 is broken in Kotlin](../audit/x005-in-kotlin-kotlin.md)
- [Any website can call this API in Kotlin](../audit/x006-in-kotlin-kotlin.md)

## Audit rules for PHP

- [SQL built by joining text in PHP](../audit/x001-in-php-php.md)
- [Private key in the project in PHP](../audit/x002-in-php-php.md)
- [Service key in the project in PHP](../audit/x003-in-php-php.md)
- [Password written in the code in PHP](../audit/x004-in-php-php.md)
- [MD5 or SHA-1 is broken in PHP](../audit/x005-in-php-php.md)
- [Any website can call this API in PHP](../audit/x006-in-php-php.md)

## Audit rules for Ruby

- [SQL built by joining text in Ruby](../audit/x001-in-ruby-ruby.md)
- [Private key in the project in Ruby](../audit/x002-in-ruby-ruby.md)
- [Service key in the project in Ruby](../audit/x003-in-ruby-ruby.md)
- [Password written in the code in Ruby](../audit/x004-in-ruby-ruby.md)
- [MD5 or SHA-1 is broken in Ruby](../audit/x005-in-ruby-ruby.md)
- [Any website can call this API in Ruby](../audit/x006-in-ruby-ruby.md)

## Audit rules for Rust

- [Private key in the project in Rust](../audit/x002-in-rust-rust.md)
- [Service key in the project in Rust](../audit/x003-in-rust-rust.md)
- [Password written in the code in Rust](../audit/x004-in-rust-rust.md)

## Audit rules for Swift

- [Private key in the project in Swift](../audit/x002-in-swift-swift.md)
- [Service key in the project in Swift](../audit/x003-in-swift-swift.md)
- [Password written in the code in Swift](../audit/x004-in-swift-swift.md)

## Audit rules for Shell

- [Private key in the project in Shell](../audit/x002-in-shell-shell.md)
- [Service key in the project in Shell](../audit/x003-in-shell-shell.md)
- [Password written in the code in Shell](../audit/x004-in-shell-shell.md)

## Audit rules for JSON

- [Private key in the project in JSON](../audit/x002-in-json-json.md)
- [Service key in the project in JSON](../audit/x003-in-json-json.md)
- [Password written in the code in JSON](../audit/x004-in-json-json.md)

## Audit rules for YAML

- [Private key in the project in YAML](../audit/x002-in-yaml-yaml.md)
- [Service key in the project in YAML](../audit/x003-in-yaml-yaml.md)
- [Password written in the code in YAML](../audit/x004-in-yaml-yaml.md)

## Audit rules for TOML

- [Private key in the project in TOML](../audit/x002-in-toml-toml.md)
- [Service key in the project in TOML](../audit/x003-in-toml-toml.md)
- [Password written in the code in TOML](../audit/x004-in-toml-toml.md)

## Audit rules for Plain text

- [Private key in the project in Plain text](../audit/x002-in-plain-text-text.md)
- [Service key in the project in Plain text](../audit/x003-in-plain-text-text.md)
- [Password written in the code in Plain text](../audit/x004-in-plain-text-text.md)

## Weaknesses

- [CWE-242: audit rules in Fenvyr](../audit/cwe-242.md)
- [CWE-120: audit rules in Fenvyr](../audit/cwe-120.md)
- [CWE-134: audit rules in Fenvyr](../audit/cwe-134.md)
- [CWE-78: audit rules in Fenvyr](../audit/cwe-78.md)
- [CWE-401: audit rules in Fenvyr](../audit/cwe-401.md)
- [CWE-338: audit rules in Fenvyr](../audit/cwe-338.md)
- [CWE-377: audit rules in Fenvyr](../audit/cwe-377.md)
- [CWE-190: audit rules in Fenvyr](../audit/cwe-190.md)
- [CWE-119: audit rules in Fenvyr](../audit/cwe-119.md)
- [CWE-248: audit rules in Fenvyr](../audit/cwe-248.md)
- [CWE-843: audit rules in Fenvyr](../audit/cwe-843.md)
- [CWE-665: audit rules in Fenvyr](../audit/cwe-665.md)
- [CWE-400: audit rules in Fenvyr](../audit/cwe-400.md)
- [CWE-391: audit rules in Fenvyr](../audit/cwe-391.md)
- [CWE-295: audit rules in Fenvyr](../audit/cwe-295.md)
- [CWE-79: audit rules in Fenvyr](../audit/cwe-79.md)
- [CWE-95: audit rules in Fenvyr](../audit/cwe-95.md)
- [CWE-346: audit rules in Fenvyr](../audit/cwe-346.md)
- [CWE-922: audit rules in Fenvyr](../audit/cwe-922.md)
- [CWE-1021: audit rules in Fenvyr](../audit/cwe-1021.md)
- [CWE-704: audit rules in Fenvyr](../audit/cwe-704.md)
- [CWE-502: audit rules in Fenvyr](../audit/cwe-502.md)
- [CWE-489: audit rules in Fenvyr](../audit/cwe-489.md)
- [CWE-396: audit rules in Fenvyr](../audit/cwe-396.md)
- [CWE-22: audit rules in Fenvyr](../audit/cwe-22.md)
- [CWE-98: audit rules in Fenvyr](../audit/cwe-98.md)
- [CWE-494: audit rules in Fenvyr](../audit/cwe-494.md)
- [CWE-732: audit rules in Fenvyr](../audit/cwe-732.md)
- [CWE-89: audit rules in Fenvyr](../audit/cwe-89.md)
- [CWE-798: audit rules in Fenvyr](../audit/cwe-798.md)
- [CWE-327: audit rules in Fenvyr](../audit/cwe-327.md)
- [CWE-942: audit rules in Fenvyr](../audit/cwe-942.md)
