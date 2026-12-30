# Test runner: Repeating tests

> Stability: 1.0 - Early development

A test can be executed several times without duplicating its code. This helps
find intermittent failures, apply repeated work to a shared resource such as a
server, and find failures caused by accumulated state. Repetition provides
evidence under the tested conditions; it does not prove that a test cannot fail.

Repeating a test is not the same as retrying it. A retry runs a failed test
again until it passes, which hides intermittent failures. A repeated test runs
every execution regardless of earlier results, and any failed execution fails
the run. To run only the tests that failed in a previous invocation, see
[rerunning failed tests][].

The repeat count is the total number of executions, including the first one.
It can be set with the `repeat` option of `test()`, `it()`, `suite()`,
`describe()`, their shorthands, and [`context.test()`][]. A default for every
test can be set with [`--experimental-test-repeat`][] or the `repeat` option of [`run()`][].
The count must be an integer between `1` and `4294967295`.

```bash
node --test --test-name-pattern='serves requests' --experimental-test-repeat=1000 server.test.js
```

The count for a test is resolved in the following order: the test's own
`repeat` option, the `repeat` option of the nearest enclosing suite, the root
value from the command line or `run()`, and finally `1`. A suite does not repeat
itself; its `repeat` option only provides the default for the tests it contains.
Inherited values replace each other rather than multiply, and `repeat: 1` opts a
test out of an inherited count. The body of a test ends the inherited scope:
subtests created while a test runs use `1` unless they set their own `repeat`
option or are declared in a suite that does.

Each execution is an ordinary sibling test under the same parent:

* The parent's concurrency limit applies to executions and ordinary siblings
  alike. A test's own `concurrency` option only applies to its subtests.
* The parent's `before()` and `after()` hooks run once. `beforeEach()` and
  `afterEach()` hooks run for every execution.
* Every execution receives a fresh [`TestContext`][], abort signal, assertion
  plan, mock tracker, and set of subtests. Module state and external resources
  are shared between executions.
* A failed execution does not stop the remaining executions. Any unexpected
  failure fails the run, and a later success does not remove an earlier failure.
* A statically skipped test produces one skipped result per execution.
* Each execution counts as one subtest in the parent's [assertion plan][].
* Test files are loaded once. Only registered tests are repeated.

```mjs
import { after, before, describe, it } from 'node:test';
import { createServer } from 'node:http';

describe('server', { repeat: 1000, concurrency: 10 }, () => {
  let server;
  before(() => {
    server = createServer((req, res) => res.end('ok')).listen(0);
  });
  after(() => server.close());

  it('serves requests', async () => {
    const res = await fetch(`http://localhost:${server.address().port}`);
    if (await res.text() !== 'ok') {
      throw new Error('unexpected response');
    }
  });
});
```

```cjs
const { after, before, describe, it } = require('node:test');
const { createServer } = require('node:http');

describe('server', { repeat: 1000, concurrency: 10 }, () => {
  let server;
  before(() => {
    server = createServer((req, res) => res.end('ok')).listen(0);
  });
  after(() => server.close());

  it('serves requests', async () => {
    const res = await fetch(`http://localhost:${server.address().port}`);
    if (await res.text() !== 'ok') {
      throw new Error('unexpected response');
    }
  });
});
```

When the repeat count is greater than `1`, the built-in reporters add a
one-based `[index/count]` suffix to the name of every execution, for example
`serves requests [3/1000]`. Test events carry a `repetition` object that
custom reporters can use to group executions. The test summary counts each
execution as one test.

All executions of a test compare against the same snapshots. Each execution
starts counting its snapshot assertions from the beginning, so snapshots that
were recorded without repetition remain valid. Snapshots shared by different
tests with the same name are still assigned in the order their assertions run.

Snapshot update mode executes every test once. With
[`--test-update-snapshots`][], `repeat` options on tests and suites are
validated but ignored, and the test runner reports a diagnostic when a count
greater than `1` is reduced to `1`. [`--experimental-test-repeat`][] and the
`repeat` option of [`run()`][] cannot be greater than `1` in update mode. Run the
tests again without update mode to check them across repetitions:

```bash
node --test --test-update-snapshots
node --test --experimental-test-repeat=10
```

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
