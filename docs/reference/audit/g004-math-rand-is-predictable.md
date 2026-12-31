# G004: math/rand is predictable

[Documentation](../README.md) · Audit rules

math/rand is predictable.

**Severity:** medium. **Weakness:** [CWE-338](../audit/cwe-338.md).

## How to fix it

Use crypto/rand for tokens and keys.

## Code the rule reports

```
import "math/rand"
```

## Code it accepts

```
import "crypto/rand"
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
