# Test runner: Test tags

> Stability: 1.0 - Early development

Tags provide string labels for tests and suites. The
[`--experimental-test-tag-filter`][] CLI flag (or the `testTagFilters`
option on [`run()`][]) selects tests using a filter expression over those
labels.

Tags avoid the need to encode metadata into test names (such as
subsystem, speed, or environment).

### Authoring tagged tests

Pass a `tags` array to `test()`, `it()`, `suite()`, or `describe()`.
Child tests inherit their suite's tags. For example, if a suite has
`tags: ['db']` and a test inside it has `tags: ['integration']`, the
test has both `db` and `integration` tags.

```mjs
import { describe, it } from 'node:test';

describe('database', { tags: ['db'] }, () => {
  it('reads a row');                                            // tags: ['db']
  it('writes a row', { tags: ['integration'] });                // tags: ['db', 'integration']
  it('reconnects after disconnect', { tags: ['flaky'] });       // tags: ['db', 'flaky']
});
```

```cjs
const { describe, it } = require('node:test');

describe('database', { tags: ['db'] }, () => {
  it('reads a row');                                            // tags: ['db']
  it('writes a row', { tags: ['integration'] });                // tags: ['db', 'integration']
  it('reconnects after disconnect', { tags: ['flaky'] });       // tags: ['db', 'flaky']
});
```

Tag values must be non-empty strings. They cannot contain whitespace or
operator characters (`&`, `|`, `!`, `(`, `)`, `*`), and cannot use the
reserved words `'and'`, `'or'`, or `'not'` (case-insensitive). Tags are
matched case-insensitively and normalized to lowercase. Duplicate tags
within the same array are removed, preserving their initial order.

Hooks (`before`, `after`, `beforeEach`, `afterEach`) do not accept a
`tags` option. They run with the tags of their enclosing suite.

### Filtering syntax

The filter expression supports:

* Identifiers: non-whitespace, non-operator characters that match a tag
  name (case-insensitive).
* `*` wildcards inside an identifier match any sequence of characters.
  A bare `*` matches any tagged test.
* Boolean operators with two equivalent forms:
  * `and` / `&&`
  * `or` / `||`
  * `not` / `!`
* Parentheses for grouping.

Word operators (`and`, `or`, `not`) must be separated by whitespace;
symbol operators (`&&`, `||`, `!`) do not require whitespace.

#### Operator precedence

The expression is evaluated with the standard precedence
`not > and > or`. Binary operators are left-associative.

| Expression     | Equivalent grouping |
| -------------- | ------------------- |
| `a or b and c` | `a or (b and c)`    |
| `not a and b`  | `(not a) and b`     |

Use parentheses to override:

| Expression                     | Selects                                  |
| ------------------------------ | ---------------------------------------- |
| `(unit or smoke) and not slow` | Tests tagged unit or smoke, but not slow |
| `db && !flaky`                 | Tests tagged db, but not flaky           |
| `*`                            | All tests with at least one tag          |

#### Untagged tests

Untagged tests behave as if they have an empty tag set. As a result:

| Filter expression        | Untagged test | Why                                 |
| ------------------------ | ------------- | ----------------------------------- |
| `db`                     | excluded      | Untagged tests have no matching tag |
| `*`                      | excluded      | Wildcard requires at least one tag  |
| `db or unit`             | excluded      | Neither tag matches                 |
| `not flaky`              | included      | The test is not tagged flaky        |
| `not flaky and not slow` | included      | The test is neither flaky nor slow  |
| `db or not flaky`        | included      | The negated branch matches          |

For example, `--experimental-test-tag-filter='not flaky'` runs every test
that is not tagged `flaky`, including all untagged tests.

#### Composing multiple filters

When [`--experimental-test-tag-filter`][] is specified multiple times, or
when an array is passed to `testTagFilters` in [`run()`][], expressions
are combined with `AND`—a test must satisfy every expression to run.
Tag filters also combine with [`--test-name-pattern`][],
[`--test-skip-pattern`][], and `.only`.

#### Reading tags from inside a test

The [`TestContext`][] object exposes the test's tags as a frozen array
through [`context.tags`][].

#### Errors

Invalid tag values throw `ERR_INVALID_ARG_VALUE` when registered.
A non-array `tags` value throws `ERR_INVALID_ARG_TYPE`. An invalid
filter expression on the CLI causes the test runner to exit with an
error before running tests.

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
