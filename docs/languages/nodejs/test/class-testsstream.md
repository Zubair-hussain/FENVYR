# Test runner: Class: TestsStream

* Extends {Readable}

A successful call to [`run()`][] method will return a new {TestsStream}
object, streaming a series of events representing the execution of the tests.
`TestsStream` will emit events, in the order of the tests definition

Some of the events are guaranteed to be emitted in the same order as the tests
are defined, while others are emitted in the order that the tests execute.

The following tables summarize all events by scope.

Test scoped events are emitted once per test or suite. Most of them come in
pairs: a declaration ordered event, buffered so that events are emitted in the
same order as the tests are defined, and one or more corresponding execution
ordered events, emitted immediately as the tests execute.

| Declaration ordered (buffered) | Execution ordered (immediate)                         |
| ------------------------------ | ----------------------------------------------------- |
| [`'test:start'`][]             | [`'test:enqueue'`][] followed by [`'test:dequeue'`][] |
| [`'test:pass'`][]              | [`'test:complete'`][] (`details.passed` is `true`)    |
| [`'test:fail'`][]              | [`'test:complete'`][] (`details.passed` is `false`)   |
| [`'test:plan'`][]              |                                                       |
| [`'test:diagnostic'`][]        |                                                       |
|                                | [`'test:log'`][]                                      |

[`'test:log'`][] is deliberately execution ordered only: it is the live
counterpart of [`'test:diagnostic'`][]'s buffered reporting.

File scoped and global events are always emitted immediately, in execution
order.

File scoped events are emitted once per test file:

| Event                | Notes                                          |
| -------------------- | ---------------------------------------------- |
| [`'test:stderr'`][]  | Only emitted if the `--test` flag is passed.   |
| [`'test:stdout'`][]  | Only emitted if the `--test` flag is passed.   |
| [`'test:summary'`][] | Per file, only when process isolation is used. |

Global events are emitted once per test run:

| Event                        | Notes                                |
| ---------------------------- | ------------------------------------ |
| [`'test:config'`][]          | Always the first event of the run.   |
| [`'test:summary'`][]         | The final cumulative summary.        |
| [`'test:coverage'`][]        | Only when code coverage is enabled.  |
| [`'test:interrupted'`][]     | Only when the run receives `SIGINT`. |
| [`'test:watch:drained'`][]   | Watch mode only.                     |
| [`'test:watch:restarted'`][] | Watch mode only.                     |

The root test also emits [`'test:plan'`][] and [`'test:diagnostic'`][] events
at the end of the run to report run level totals. These
[`'test:diagnostic'`][] events have their `kind` property set to `'summary'`.

### Event lifecycle

The tables above group the events; the diagram below places them on a
timeline. The declaration ordered events form the main spine, buffered so that
a reporter sees them in source order, while each execution ordered twin is
emitted immediately, when the work actually happens. In particular,
[`'test:start'`][] marks when a test begins _reporting_ its own and its
subtests' status, not when its body begins executing; that moment is
[`'test:dequeue'`][].

```text
                     node:test reporter event lifecycle
   main spine = DECLARATION order (buffered; matches source order)
   right side = EXECUTION order (emitted immediately); ◄ marks each twin

  RUN START
  ─────────
   test:config       the configuration of the run, before any other event

  LEAF TEST
  ─────────
   ┌──────────────┐                   test:enqueue
   │ test:start   │ ◄──── twins ────  (queued for execution;
   └──────────────┘                    type: 'suite' | 'test')
        │  begins REPORTING           test:dequeue
        │  (not the start of          (about to run; emitted right
        │   the test body)             before the test body runs)
        │
        │     [ between the twins, on the execution timeline, the test
        │       body runs: context.log() emits test:log live, and
        │       test:stdout / test:stderr stream with --test ]
        │
        ▼
   ┌───────────────────────┐
   │ test:pass │ test:fail │ ◄──── twin ────  test:complete
   └───────────────────────┘   result         (details.passed says which)
        │
        ▼
   test:diagnostic    the test's own context.diagnostic() messages,
                      buffered while it runs, flushed after its result

  SUITE / PARENT TEST   (each subtest is the whole LEAF flow above)
  ───────────────────
   test:start ─► [ full flow of each subtest ... ] ─►
        test:plan (count = subtests) ─► test:pass │ test:fail ─►
        test:diagnostic

  RUN-LEVEL FINALE   (root, after all top-level tests)
  ────────────────
   test:plan         top-level count
        │
        ▼
   test:diagnostic   x N   tests, suites, pass, fail, cancelled,
        │                  skipped, todo, duration_ms (+ coverage errors)
        ▼
   test:coverage     only if coverage is enabled
        │
        ▼
   test:summary  ─►  stream ends

  INTERRUPTION   (SIGINT, e.g. Ctrl+C, while tests are still running)
  ────────────
   test:interrupted   the innermost tests still running at that moment
        │             (not emitted if none were running)
        ▼
   the run exits immediately — the buffered spine never flushes, so
   neither the finale above nor those tests' own results are emitted
```

### Event: `'test:coverage'`

* `data` {Object}
  * `summary` {Object} An object containing the coverage report.
    * `files` {Array} An array of coverage reports for individual files. Each
      report is an object with the following schema:
      * `path` {string} The absolute path of the file.
      * `totalLineCount` {number} The total number of lines.
      * `totalBranchCount` {number} The total number of branches.
      * `totalFunctionCount` {number} The total number of functions.
      * `coveredLineCount` {number} The number of covered lines.
      * `coveredBranchCount` {number} The number of covered branches.
      * `coveredFunctionCount` {number} The number of covered functions.
      * `coveredLinePercent` {number} The percentage of lines covered.
      * `coveredBranchPercent` {number} The percentage of branches covered.
      * `coveredFunctionPercent` {number} The percentage of functions covered.
      * `functions` {Array} An array of functions representing function
        coverage.
        * `name` {string} The name of the function.
        * `line` {number} The line number where the function is defined.
        * `count` {number} The number of times the function was called.
      * `branches` {Array} An array of branches representing branch coverage.
        * `line` {number} The line number where the branch is defined.
        * `count` {number} The number of times the branch was taken.
      * `lines` {Array} An array of lines representing line
        numbers and the number of times they were covered.
        * `line` {number} The line number.
        * `count` {number} The number of times the line was covered.
    * `thresholds` {Object} An object containing whether or not the coverage for
      each coverage type.
      * `function` {number} The function coverage threshold.
      * `branch` {number} The branch coverage threshold.
      * `line` {number} The line coverage threshold.
    * `totals` {Object} An object containing a summary of coverage for all
      files.
      * `totalLineCount` {number} The total number of lines.
      * `totalBranchCount` {number} The total number of branches.
      * `totalFunctionCount` {number} The total number of functions.
      * `coveredLineCount` {number} The number of covered lines.
      * `coveredBranchCount` {number} The number of covered branches.
      * `coveredFunctionCount` {number} The number of covered functions.
      * `coveredLinePercent` {number} The percentage of lines covered.
      * `coveredBranchPercent` {number} The percentage of branches covered.
      * `coveredFunctionPercent` {number} The percentage of functions covered.
    * `workingDirectory` {string} The working directory when code coverage
      began. This is useful for displaying relative path names in case the tests
      changed the working directory of the Node.js process.
  * `nesting` {number} The nesting level of the test.

Emitted when code coverage is enabled and all tests have completed.

### Event: `'test:complete'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `details` {Object} Additional execution metadata.
    * `passed` {boolean} Whether the test passed or not.
    * `duration_ms` {number} The duration of the test in milliseconds.
    * `error` {Error|undefined} An error wrapping the error thrown by the test
      if it did not pass.
      * `cause` {Error} The actual error thrown by the test.
    * `type` {string|undefined} The type of the test, used to denote whether
      this is a suite.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.
  * `testNumber` {number} The ordinal number of the test.
  * `todo` {string|boolean|undefined} Present if [`context.todo`][] is called
  * `skip` {string|boolean|undefined} Present if [`context.skip`][] is called

Emitted when a test completes its execution.
This event is not emitted in the same order as the tests are
defined.
The corresponding declaration ordered events are `'test:pass'` and `'test:fail'`.

### Event: `'test:config'`

> Stability: 1 - Experimental

* `data` {Object}
  * `branchCoverage` {number|undefined} The minimum percent of covered branches.
    `undefined` if code coverage is disabled.
  * `concurrency` {number} The maximum number of test files, or of top-level
    tests if the tests run in the current process, that run concurrently.
  * `coverage` {boolean} Whether code coverage was requested.
  * `coverageExcludeGlobs` {string\[]|undefined} The globs of the files excluded
    from code coverage. `undefined` if there are none, or if code coverage is
    disabled.
  * `coverageIncludeAll` {boolean|undefined} Whether files that were not loaded
    are included in code coverage. `undefined` if code coverage is disabled.
  * `coverageIncludeGlobs` {string\[]|undefined} The globs of the files included
    in code coverage. `undefined` if there are none, or if code coverage is
    disabled.
  * `functionCoverage` {number|undefined} The minimum percent of covered
    functions. `undefined` if code coverage is disabled.
  * `isolation` {string|undefined} The type of test isolation, either
    `'process'` or `'none'`. `undefined` if `mode` is `'file'`.
  * `lineCoverage` {number|undefined} The minimum percent of covered lines.
    `undefined` if code coverage is disabled.
  * `mode` {string} How the run was started. Possible values are:
    * `'cli'`: Using the [`--test`][] flag.
    * `'run'`: Using [`run()`][].
    * `'file'`: By executing a file that uses the test runner directly, without
      the [`--test`][] flag.
  * `only` {boolean} Whether the run was configured to only execute tests that
    have the `only` option set.
  * `randomSeed` {number|undefined} The seed used to randomize the execution
    order, including when it was generated by the test runner. `undefined` if the
    order is not randomized.
  * `repeat` {number} The default number of times each test is executed.
  * `shard` {Object|undefined} The shard being executed. `undefined` if the tests
    are not sharded.
    * `index` {number} The one-based index of the shard.
    * `total` {number} The total number of shards.
  * `testNamePatterns` {string\[]|undefined} The string representations of the
    regular expressions selecting the tests to run by name, such as `'/foo/i'`.
    `undefined` if there are none.
  * `testSkipPatterns` {string\[]|undefined} The string representations of the
    regular expressions selecting the tests to skip by name. `undefined` if there
    are none.
  * `testTagFilters` {string\[]|undefined} The [tag filter][Test tags] expressions.
    A test has to match all of them to run. `undefined` if there are none.
  * `timeout` {number|undefined} The number of milliseconds after which the test
    execution fails. `undefined` if there is no timeout.
  * `watch` {boolean} Whether the test runner is in watch mode.

Emitted once, before any other event, with the configuration in effect for the
run. The values are resolved from the command-line flags, the configuration file
and the options passed to [`run()`][], and include the defaults.

In watch mode, this event is not emitted again when the tests are restarted.

When tests run with process isolation, flags passed to the child processes using
the `execArgv` option of [`run()`][] are not reflected in this event.

### Event: `'test:dequeue'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.
  * `type` {string} The test type. Either `'suite'` or `'test'`.

Emitted when a test is dequeued, right before it is executed.
This event is not guaranteed to be emitted in the same order as the tests are
defined. The corresponding declaration ordered event is `'test:start'`.

### Event: `'test:diagnostic'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `kind` {string|undefined} The kind of diagnostic message. It is `undefined`
    for regular messages, including the ones reported using
    [`context.diagnostic`][]. Possible values are:
    * `'summary'`: One of the run level totals (`tests`, `suites`, `pass`,
      `fail`, `cancelled`, `skipped`, `todo` and `duration_ms`) reported by the
      root test at the end of the run. The same information is available in a
      structured form in the [`'test:summary'`][] event.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `message` {string} The diagnostic message.
  * `nesting` {number} The nesting level of the test.
  * `level` {string} The severity level of the diagnostic message.
    Possible values are:
    * `'info'`: Informational messages.
    * `'warn'`: Warnings.
    * `'error'`: Errors.

Emitted when [`context.diagnostic`][] is called.
This event is guaranteed to be emitted in the same order as the tests are
defined.

### Event: `'test:enqueue'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.
  * `type` {string} The test type. Either `'suite'` or `'test'`.

Emitted when a test is enqueued for execution.

### Event: `'test:fail'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `details` {Object} Additional execution metadata.
    * `duration_ms` {number} The duration of the test in milliseconds.
    * `error` {Error} An error wrapping the error thrown by the test.
      * `cause` {Error} The actual error thrown by the test.
    * `type` {string|undefined} The type of the test, used to denote whether
      this is a suite.
    * `attempt` {number|undefined} The attempt number of the test run,
      present only when using the [`--test-rerun-failures`][] flag.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.
  * `testNumber` {number} The ordinal number of the test.
  * `todo` {string|boolean|undefined} Present if [`context.todo`][] is called
  * `skip` {string|boolean|undefined} Present if [`context.skip`][] is called

Emitted when a test fails.
This event is guaranteed to be emitted in the same order as the tests are
defined.
The corresponding execution ordered event is `'test:complete'`.

### Event: `'test:interrupted'`

* `data` {Object}
  * `tests` {Array} An array of objects containing information about the
    interrupted tests.
    * `column` {number|undefined} The column number where the test is defined,
      or `undefined` if the test was run through the REPL.
    * `file` {string|undefined} The path of the test file,
      `undefined` if test was run through the REPL.
    * `line` {number|undefined} The line number where the test is defined, or
      `undefined` if the test was run through the REPL.
    * `name` {string} The test name.
    * `nesting` {number} The nesting level of the test.
    * `repetition` {Object|undefined} Present when the test is one execution of
      a [repeated test][repeating tests] with a repeat count greater than `1`.
      This property is experimental.
      * `groupId` {number} The `testId` of the first execution of the group.
        Shared by every execution of the same declaration within its parent.
        Like `testId`, it is unique only within the test file's process.
      * `index` {number} The zero-based index of this execution.
      * `count` {number} The total number of executions in the group.

Emitted when the test runner is interrupted by a `SIGINT` signal (e.g., when
pressing <kbd>Ctrl</kbd>+<kbd>C</kbd>). The event contains information about
the tests that were running at the time of interruption.

When using process isolation (the default), the test name will be the file path
since the parent runner only knows about file-level tests. When using
`--test-isolation=none`, the actual test name is shown.

### Event: `'test:log'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `data` {any} The structured payload passed to [`context.log`][], or
    `undefined` if none was provided. The test runner does not interpret this
    value.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `message` {string} The log message.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `testId` {number} A numeric identifier for the test instance that emitted
    the log message.

Emitted when [`context.log`][] is called. Unlike [`'test:diagnostic'`][],
this event is emitted immediately, in the order that the tests execute,
making it suitable for reporters that render test output unbuffered.

### Event: `'test:pass'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `details` {Object} Additional execution metadata.
    * `duration_ms` {number} The duration of the test in milliseconds.
    * `type` {string|undefined} The type of the test, used to denote whether
      this is a suite.
    * `attempt` {number|undefined} The attempt number of the test run,
      present only when using the [`--test-rerun-failures`][] flag.
    * `passed_on_attempt` {number|undefined} The attempt number the test passed on,
      present only when using the [`--test-rerun-failures`][] flag.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.
  * `testNumber` {number} The ordinal number of the test.
  * `todo` {string|boolean|undefined} Present if [`context.todo`][] is called
  * `skip` {string|boolean|undefined} Present if [`context.skip`][] is called

Emitted when a test passes.
This event is guaranteed to be emitted in the same order as the tests are
defined.
The corresponding execution ordered event is `'test:complete'`.

### Event: `'test:plan'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `nesting` {number} The nesting level of the test.
  * `count` {number} The number of subtests that have ran.

Emitted when all subtests have completed for a given test.
This event is guaranteed to be emitted in the same order as the tests are
defined.

### Event: `'test:start'`

* `data` {Object}
  * `column` {number|undefined} The column number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation. May differ from
    `file` when the test is defined in a module imported by the entry file.
  * `file` {string|undefined} The path of the test file,
    `undefined` if test was run through the REPL.
  * `line` {number|undefined} The line number where the test is defined, or
    `undefined` if the test was run through the REPL.
  * `name` {string} The test name.
  * `nesting` {number} The nesting level of the test.
  * `parentId` {number|undefined} The `testId` of the enclosing test, or
    `undefined` for top-level tests. Lets custom reporters track lineage
    when concurrent siblings at the same nesting level interleave.
  * `repetition` {Object|undefined} Present when the test is one execution of a
    [repeated test][repeating tests] with a repeat count greater than `1`.
    This property is experimental.
    * `groupId` {number} The `testId` of the first execution of the group.
      Shared by every execution of the same declaration within its parent.
      Like `testId`, it is unique only within the test file's process.
    * `index` {number} The zero-based index of this execution.
    * `count` {number} The total number of executions in the group.
  * `tags` {string\[]} The flattened lowercased tags declared on the test
    and its ancestor suites, in declaration order. Empty for untagged tests.
    See [Test tags][].
  * `testId` {number} A numeric identifier for this test instance, unique
    within the test file's process. Consistent across all events for the same
    test instance, enabling reliable correlation in custom reporters.

Emitted when a test starts reporting its own and its subtests status.
This event is guaranteed to be emitted in the same order as the tests are
defined.
The corresponding execution ordered event is `'test:dequeue'`.

### Event: `'test:stderr'`

* `data` {Object}
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation.
  * `file` {string} The path of the test file.
  * `message` {string} The message written to `stderr`.

Emitted when a running test writes to `stderr`.
This event is only emitted if `--test` flag is passed.
This event is not guaranteed to be emitted in the same order as the tests are
defined.

### Event: `'test:stdout'`

* `data` {Object}
  * `entryFile` {string|undefined} The path of the test file that was
    executed as the entry point of the child process that emitted this event.
    Only present when tests run with process isolation.
  * `file` {string} The path of the test file.
  * `message` {string} The message written to `stdout`.

Emitted when a running test writes to `stdout`.
This event is only emitted if `--test` flag is passed.
This event is not guaranteed to be emitted in the same order as the tests are
defined.

### Event: `'test:summary'`

* `data` {Object}
  * `counts` {Object} An object containing the counts of various test results.
    * `cancelled` {number} The total number of cancelled tests.
    * `failed` {number} The total number of failed tests.
    * `passed` {number} The total number of passed tests.
    * `skipped` {number} The total number of skipped tests.
    * `suites` {number} The total number of suites run.
    * `tests` {number} The total number of tests run, excluding suites.
    * `todo` {number} The total number of TODO tests.
    * `topLevel` {number} The total number of top level tests and suites.
  * `duration_ms` {number} The duration of the test run in milliseconds.
  * `file` {string|undefined} The path of the test file that generated the
    summary. If the summary corresponds to multiple files, this value is
    `undefined`.
  * `success` {boolean} Indicates whether or not the test run is considered
    successful or not. If any error condition occurs, such as a failing test or
    unmet coverage threshold, this value will be set to `false`.

Emitted when a test run completes. This event contains metrics pertaining to
the completed test run, and is useful for determining if a test run passed or
failed. If process-level test isolation is used, a `'test:summary'` event is
generated for each test file in addition to a final cumulative summary.

### Event: `'test:watch:drained'`

Emitted when no more tests are queued for execution in watch mode.

### Event: `'test:watch:restarted'`

Emitted when one or more tests are restarted due to a file change in watch mode.

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
