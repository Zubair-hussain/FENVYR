# Test runner: Watch mode

> Stability: 2 - Stable

The Node.js test runner supports running in watch mode by passing the `--watch` flag:

```bash
node --test --watch
```

In watch mode, the test runner will watch for changes to test files and
their dependencies. When a change is detected, the test runner will
rerun the tests affected by the change.
The test runner will continue to run until the process is terminated.

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
