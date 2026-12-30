# Queueing a Series of State Updates

Setting a state variable will queue another render. But sometimes you might want to perform multiple operations on the value before queueing the next render. To do this, it helps to understand how React batches state updates.

* What "batching" is and how React uses it to process multiple state updates
* How to apply several updates to the same state variable in a row

---
Source: React documentation by Meta, https://react.dev/learn/queueing-a-series-of-state-updates. Licence: CC BY 4.0.
