# G005: HTTP server without timeouts

[Documentation](../README.md) · Audit rules

HTTP server without timeouts.

**Severity:** medium. **Weakness:** [CWE-400](../audit/cwe-400.md).

## How to fix it

Use http.Server with ReadHeaderTimeout set.

## Code the rule reports

```
http.ListenAndServe(a, h)
```

## Code it accepts

```
srv.ListenAndServe()
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
