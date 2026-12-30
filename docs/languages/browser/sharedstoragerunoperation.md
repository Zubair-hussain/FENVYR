# SharedStorageRunOperation

The **`SharedStorageRunOperation`** interface of the `Shared Storage API` represents a [Run output gate](https://developer.mozilla.org/en-US/docs/Web/API/Shared_Storage_API#run) operation.

## Instance methods

- `run()` (deprecated)
  - : Defines the structure to which the `run()` method defined inside a Run output gate operation should conform.

## Examples

In this example, a class called `ReachMeasurementOperation` is defined in a worklet and is registered using `SharedStorageWorkletGlobalScope.register()` with the name `reach-measurement`. `SharedStorageRunOperation` defines the structure to which this class must conform, essentially defining the parameters required for the `run()` method. Other than this requirement, the functionality of the class can be defined flexibly.

```js
// reach-measurement-worklet.js
const SCALE_FACTOR = 65536;

function convertContentIdToBucket(contentId) {
  return BigInt(contentId);
}

class ReachMeasurementOperation {
  async run(data) {
    const { contentId } = data;

    // Read from Shared Storage
    const key = "has-reported-content";
    const hasReportedContent = (await this.sharedStorage.get(key)) === "true";

    // Do not report if a report has been sent already
    if (hasReportedContent) {
      return;
    }

    // Generate the aggregation key and the aggregatable value
    const bucket = convertContentIdToBucket(contentId);
    const value = 1 * SCALE_FACTOR;

    // Send an aggregatable report via the Private Aggregation API
    privateAggregation.sendHistogramReport({ bucket, value });

    // Set the report submission status flag
    await this.sharedStorage.set(key, true);
  }
}

// Register the operation
register("reach-measurement", ReachMeasurementOperation);
```

> [!NOTE]
> It is possible to define and register multiple operations in the same shared storage worklet module script with different names. See `SharedStorageOperation` for an example.

In the main browsing context, the `reach-measurement` operation is invoked using the `WindowSharedStorage.run()` method:

```js
async function measureUniqueReach() {
  // Load the Shared Storage worklet
  await window.sharedStorage.worklet.addModule("reach-measurement-worklet.js");

  // Run the reach measurement operation
  await window.sharedStorage.run("reach-measurement", {
    data: { contentId: "1234" },
  });
}

measureUniqueReach();
```

For more details about this example, see [Unique reach measurement](https://privacysandbox.google.com/private-advertising/private-aggregation/unique-reach). See [Shared Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Shared_Storage_API) for more examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SharedStorageRunOperation. Licence: CC BY-SA 2.5, code examples CC0.
