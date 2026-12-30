# Test runner: Class: SuiteContext

An instance of `SuiteContext` is passed to each suite function in order to
interact with the test runner. However, the `SuiteContext` constructor is not
exposed as part of the API.

### `context.filePath`

The absolute path of the test file that created the current suite. If a test
file imports additional modules that generate suites, the imported suites will
return the path of the root test file.

### `context.fullName`

The name of the suite and each of its ancestors, separated by `>`.

### `context.name`

The name of the suite.

### `context.signal`

* Type: {AbortSignal}

Can be used to abort test subtasks when the test has been aborted.

### `context.passed`

* Type: {boolean}

Indicates whether the suite and all of its subtests have passed.

### `context.attempt`

* Type: {number}

The attempt number of the suite. This value is zero-based, so the first attempt is `0`,
the second attempt is `1`, and so on. This property is useful in conjunction with the
`--test-rerun-failures` option to determine the attempt number of the current run.

### `context.tags`

> Stability: 1.0 - Early development

* Type: {string\[]}

A frozen array of the suite's flattened lowercased tags, in declaration
order, including any tags inherited from ancestor suites. Empty when the
suite has no tags. See [Test tags][].

### `context.workerId`

* Type: {number|undefined}

The unique identifier of the worker running the current test file. This value
is derived from the `NODE_TEST_WORKER_ID` environment variable, and is
`undefined` when not running in a test context.

### `context.diagnostic(message)`

* `message` {string} A diagnostic message to output.

Output a diagnostic message. This is typically used for logging information
about the current suite or its tests.

```js
test.describe('my suite', (suite) => {
  suite.diagnostic('Suite diagnostic message');
});
```

### `context.log(message[, data])`

* `message` {string} Message to be reported.
* `data` {any} Optional structured payload attached to the message. The test
  runner passes it through untouched.

Write a log message to the output. The resulting [`'test:log'`][] event is
emitted immediately, in the order that the tests execute.

```js
test.describe('my suite', (suite) => {
  suite.log('Suite log message');
});
```

### `context.before([fn][, options])`

* `fn` {Function|AsyncFunction} The hook function. The first argument
  to this function is a [`SuiteContext`][] object. If the hook uses callbacks,
  the callback function is passed as the second argument. **Default:** A no-op
  function.
* `options` {Object} Configuration options for the hook. The following
  properties are supported:
  * `signal` {AbortSignal} Allows aborting an in-progress hook.
  * `timeout` {number} A number of milliseconds the hook will fail after.
    If unspecified, subtests inherit this value from their parent.
    **Default:** `Infinity`.

This function registers a hook that runs before the tests of the current suite. It behaves
like [`before()`][] called inside the suite function.

### `context.beforeEach([fn][, options])`

* `fn` {Function|AsyncFunction} The hook function. The first argument
  to this function is a [`TestContext`][] object. If the hook uses callbacks,
  the callback function is passed as the second argument. **Default:** A no-op
  function.
* `options` {Object} Configuration options for the hook. The following
  properties are supported:
  * `signal` {AbortSignal} Allows aborting an in-progress hook.
  * `timeout` {number} A number of milliseconds the hook will fail after.
    If unspecified, subtests inherit this value from their parent.
    **Default:** `Infinity`.

This function registers a hook that runs before each test in the current suite. It behaves
like [`beforeEach()`][] called inside the suite function.

```js
test.describe('my suite', (suite) => {
  suite.beforeEach((t) => {
    t.value = 42;
  });

  suite.test('my test', (t) => {
    // t.value is 42 here.
  });
});
```

### `context.after([fn][, options])`

* `fn` {Function|AsyncFunction} The hook function. The first argument
  to this function is a [`SuiteContext`][] object. If the hook uses callbacks,
  the callback function is passed as the second argument. **Default:** A no-op
  function.
* `options` {Object} Configuration options for the hook. The following
  properties are supported:
  * `signal` {AbortSignal} Allows aborting an in-progress hook.
  * `timeout` {number} A number of milliseconds the hook will fail after.
    If unspecified, subtests inherit this value from their parent.
    **Default:** `Infinity`.

This function registers a hook that runs after the tests of the current suite have finished. It behaves
like [`after()`][] called inside the suite function.

### `context.afterEach([fn][, options])`

* `fn` {Function|AsyncFunction} The hook function. The first argument
  to this function is a [`TestContext`][] object. If the hook uses callbacks,
  the callback function is passed as the second argument. **Default:** A no-op
  function.
* `options` {Object} Configuration options for the hook. The following
  properties are supported:
  * `signal` {AbortSignal} Allows aborting an in-progress hook.
  * `timeout` {number} A number of milliseconds the hook will fail after.
    If unspecified, subtests inherit this value from their parent.
    **Default:** `Infinity`.

This function registers a hook that runs after each test in the current suite. It behaves
like [`afterEach()`][] called inside the suite function.

### `context.test([name][, options][, fn])`

* `name` {string} The name of the test, which is displayed when reporting test
  results. **Default:** The `name` property of `fn`, or `'<anonymous>'` if `fn`
  does not have a name.
* `options` {Object} Configuration options for the test. This supports the
  same options as [`test([name][, options][, fn])`][`test()`].
* `fn` {Function|AsyncFunction} The function under test. The first argument
  to this function is a [`TestContext`][] object. If the test uses callbacks,
  the callback function is passed as the second argument. **Default:** A no-op
  function.
* Returns: {Promise} Immediately fulfilled with `undefined`.

This function declares a test in the current suite. It behaves like
[`test()`][] called inside the suite function: the test runs after the suite
function has returned, so the returned promise does not need to be awaited.

```js
test.describe('my suite', (suite) => {
  suite.test('my test', (t) => {
    // Some relevant assertion here
  });
});
```

[HTML structured clone algorithm]: https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Structured_clone_algorithm
[TAP]: https://testanything.org/
[Test tags]: #test-tags
[`'test:complete'`]: #event-testcomplete
[`'test:config'`]: #event-testconfig
[`'test:coverage'`]: #event-testcoverage
[`'test:dequeue'`]: #event-testdequeue
[`'test:diagnostic'`]: #event-testdiagnostic
[`'test:enqueue'`]: #event-testenqueue
[`'test:fail'`]: #event-testfail
[`'test:interrupted'`]: #event-testinterrupted
[`'test:log'`]: #event-testlog
[`'test:pass'`]: #event-testpass
[`'test:plan'`]: #event-testplan
[`'test:start'`]: #event-teststart
[`'test:stderr'`]: #event-teststderr
[`'test:stdout'`]: #event-teststdout
[`'test:summary'`]: #event-testsummary
[`'test:watch:drained'`]: #event-testwatchdrained
[`'test:watch:restarted'`]: #event-testwatchrestarted
[`--experimental-test-coverage`]: cli.md#--experimental-test-coverage
[`--experimental-test-module-mocks`]: cli.md#--experimental-test-module-mocks
[`--experimental-test-repeat`]: cli.md#--experimental-test-repeat
[`--experimental-test-tag-filter`]: cli.md#--experimental-test-tag-filterexpr
[`--import`]: cli.md#--importmodule
[`--no-strip-types`]: cli.md#--no-strip-types
[`--test-concurrency`]: cli.md#--test-concurrency
[`--test-coverage-exclude`]: cli.md#--test-coverage-exclude
[`--test-coverage-include`]: cli.md#--test-coverage-include
[`--test-forbid-only`]: cli.md#--test-forbid-only
[`--test-name-pattern`]: cli.md#--test-name-pattern
[`--test-only`]: cli.md#--test-only
[`--test-reporter-destination`]: cli.md#--test-reporter-destination
[`--test-reporter`]: cli.md#--test-reporter
[`--test-rerun-failures`]: cli.md#--test-rerun-failures
[`--test-skip-pattern`]: cli.md#--test-skip-pattern
[`--test-update-snapshots`]: cli.md#--test-update-snapshots
[`--test`]: cli.md#--test
[`MockFunctionContext`]: #class-mockfunctioncontext
[`MockPropertyContext`]: #class-mockpropertycontext
[`MockTimers`]: #class-mocktimers
[`MockTracker.method`]: #mockmethodobject-methodname-implementation-options
[`MockTracker`]: #class-mocktracker
[`NODE_V8_COVERAGE`]: cli.md#node_v8_coveragedir
[`SuiteContext`]: #class-suitecontext
[`TestContext`]: #class-testcontext
[`TracingChannel`]: diagnostics_channel.md#class-tracingchannel
[`after()`]: #afterfn-options
[`afterEach()`]: #aftereachfn-options
[`assert.deepStrictEqual()`]: assert.md#assertdeepstrictequalactual-expected-message
[`assert.throws`]: assert.md#assertthrowsfn-error-message
[`before()`]: #beforefn-options
[`beforeEach()`]: #beforeeachfn-options
[`context.diagnostic`]: #contextdiagnosticmessage
[`context.log`]: #contextlogmessage-data
[`context.skip`]: #contextskipmessage
[`context.tags`]: #contexttags
[`context.test()`]: #contexttestname-options-fn
[`context.todo`]: #contexttodomessage
[`describe()`]: #describename-options-fn
[`diagnostics_channel`]: diagnostics_channel.md
[`glob(7)`]: https://man7.org/linux/man-pages/man7/glob.7.html
[`it()`]: #itname-options-fn
[`run()`]: #runoptions
[`suite()`]: #suitename-options-fn
[`test()`]: #testname-options-fn
[assertion plan]: #contextplancountoptions
[code coverage]: #collecting-code-coverage
[configuration files]: cli.md#--config-filepath---config-file
[describe options]: #describename-options-fn
[it options]: #testname-options-fn
[module customization hooks]: module.md#customization-hooks
[repeating tests]: #repeating-tests
[rerunning failed tests]: #rerunning-failed-tests
[running tests from the command line]: #running-tests-from-the-command-line
[stream.compose]: stream.md#streamcomposestreams
[subtests]: #subtests
[suite options]: #suitename-options-fn
[test reporters]: #test-reporters
[test runner execution model]: #test-runner-execution-model

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
