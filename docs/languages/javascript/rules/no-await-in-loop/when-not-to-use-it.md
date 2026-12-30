# no-await-in-loop: When Not To Use It

In many cases the iterations of a loop are not actually independent of each other, and awaiting in
the loop is correct. As a few examples:

* Any code that should run serially, such as implementing a countdown, or processing items sequentially (when each item is already processed in parallel), as in this example:

    ```js
    async function printCountdown() {
        for (let i = 0; i < 10; i++) {
            await new Promise(resolve => setTimeout(resolve, 1000)); // sleep 1 second
            console.log(i);
        }
    }
    ```

* Using standard browser/OS APIs that are inherently serial (as controlled by the underlying operating system), such as `File` or directory contents reading, as in this example:

    ```js
    async function writeNumbersToFile() {
        for (let i = 0; i < 100; i++) {
            // Doing this in parallel would interleave (garble) the resulting file contents.
            await fileWriteStream.write(i + "\n");
        }
    }
    ```

* Any code where the creation of the Promise allocates a bounded resource (RAM, file descriptors, network bandwidth), as in this example:

    ```js
    async function streamingProcess() {
        for (let i = 0; i < 10; i++) {
            await ramIntensiveAction(data[i]);
        }
    }
    ```

    ```js
    async function checkFiles() {
        for (let i = 0; i < 10000; i++) {
            // Here some concurrency may be desirable to reduce I/O bottlenecks,
            // but not unbounded concurrency as that will fail,
            // running out of file descriptors.
            await openFileAndThrowIfContentsMeetCondition(filenames[i]);
        }
    }
    ```

* The output of one iteration might be used as the input to another.

    ```js
    async function loopIterationsDependOnEachOther() {
        let previousResult = null;
        for (let i = 0; i < 10; i++) {
            const result = await doSomething(i, previousResult);
            if (someCondition(result, previousResult)) {
                break;
            } else {
                previousResult = result;
            }
        }
    }
    ```

    The previous examples were all similar to this, but they relied on a _side effect_ of one iteration being needed for the next, while this example has the dependency explicit via a result variable.

* Loops may be used to retry asynchronous operations that were unsuccessful.

    ```js
    async function retryUpTo10Times() {
        for (let i = 0; i < 10; i++) {
            const wasSuccessful = await tryToDoSomething();
            if (wasSuccessful)
                return 'succeeded!';
            // wait to try again.
            await new Promise(resolve => setTimeout(resolve, 1000));
        }
        return 'failed!';
    }
    ```

* Loops may be used to prevent your code from sending an excessive amount of requests in parallel.

    ```js
    async function makeUpdatesToRateLimitedApi(thingsToUpdate) {
        // we'll exceed our rate limit if we make all the network calls in parallel.
        for (const thing of thingsToUpdate) {
            await updateThingWithRateLimitedApi(thing);
        }
    }
    ```

In such cases it makes sense to use `await` within a
loop and it is recommended to disable the rule via a standard ESLint disable comment.

---
Source: ESLint, https://eslint.org/docs/latest/rules/no-await-in-loop. Licence: MIT.
