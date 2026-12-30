# Test runner: Rerunning failed tests

The test runner supports persisting the state of the run to a file, allowing
the test runner to rerun failed tests without having to re-run the entire test suite.
Use the [`--test-rerun-failures`][] command-line option to specify a file path where the
state of the run is stored. if the state file does not exist, the test runner will
create it.
the state file is a JSON file that contains an array of run attempts.
Each run attempt is an object mapping successful tests to the attempt they have passed in.
The key identifying a test in this map is the test file path, with the line and column where the test is defined.
When tests run with process isolation and a test is defined outside of the test file being run,
for example in a helper shared by several test files,
the key is prefixed with the path of that test file.
in a case where a test defined in a specific location is run multiple times,
for example within a function or a loop,
a counter will be appended to the key, to disambiguate the test runs.
note changing the order of test execution or the location of a test can lead the test runner
to consider tests as passed on a previous attempt,
meaning `--test-rerun-failures` should be used when tests run in a deterministic order.

example of a state file:

```json
[
  {
    "test.js:10:5": { "passed_on_attempt": 0, "name": "test 1" }
  },
  {
    "test.js:10:5": { "passed_on_attempt": 0, "name": "test 1" },
    "test.js:20:5": { "passed_on_attempt": 1, "name": "test 2" }
  }
]
```

in this example, there are two run attempts, with two tests defined in `test.js`,
the first test succeeded on the first attempt, and the second test succeeded on the second attempt.

When the `--test-rerun-failures` option is used, the test runner will only run tests that have not yet passed.
A `todo` test that fails counts as not yet passed and is rerun, even though its failure does not
cause the test run to fail.

```bash
node --test-rerun-failures /path/to/state/file
```

A [repeated test][repeating tests] is rerun as a group. If any execution of the
group failed, every execution runs again on the next invocation, using the
repeat count configured for that invocation, together with all of their
subtests. A group whose executions all passed is reported as a single passing
test, like a test that ran once, even if the configured repeat count has changed
since. Start a fresh run to apply a new repeat count to groups that already
passed.

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
