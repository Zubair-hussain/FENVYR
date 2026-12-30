# RTCStatsReport: Instance methods

- `RTCStatsReport.entries()`
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains a two-member array of `[id, statistic-dictionary]` for each element in the `RTCStatsReport` object, in insertion order.
- `RTCStatsReport.forEach()`
  - : Calls `callbackFn` once for each key-value pair present in the `RTCStatsReport` object, in insertion order.
    If a `thisArg` parameter is provided to `forEach`, it will be used as the `this` value for each callback.
- `RTCStatsReport.get()`
  - : Returns the statistics dictionary associated with the passed `id`, or `undefined` if there is none.
- `RTCStatsReport.has()`
  - : Returns a boolean indicating whether the `RTCStatsReport` contains a statistics dictionary associated with the specified `id`.
- `RTCStatsReport.keys()`
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the keys (IDs) for each element in the `RTCStatsReport` object, in insertion order.
- `RTCStatsReport.values()`
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the values (statistics object) for each element in the `RTCStatsReport` object, in insertion order.
- [`RTCStatsReport[Symbol.iterator]()`](https://developer.mozilla.org/en-US/docs/Web/API/RTCStatsReport/Symbol.iterator)
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains a two-member array of `[id, statistic-dictionary]` for each element in the `RTCStatsReport` object, in insertion order.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCStatsReport. Licence: CC BY-SA 2.5, code examples CC0.
