# PerformanceTimingConfidence: Examples

### Basic usage

This example uses a `PerformanceObserver` to retrieve confidence data from observed `PerformanceNavigationTiming` entries.

```js
const observer = new PerformanceObserver((list) => {
  list.getEntries().forEach((entry) => {
    console.log(
      `${entry.name} confidence: ${entry.confidence.value}`,
      `Trigger rate: ${entry.confidence.randomizedTriggerRate}`,
    );
  });
});

observer.observe({ type: "navigation", buffered: true });
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceTimingConfidence. Licence: CC BY-SA 2.5, code examples CC0.
