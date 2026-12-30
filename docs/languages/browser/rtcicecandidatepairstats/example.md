# RTCIceCandidatePairStats: Example

This example computes the average time elapsed between connectivity checks.

```js
if (rtcStats && rtcStats.type === "candidate-pair") {
  let elapsed =
    (rtcStats.lastRequestTimestamp - rtcStats.firstRequestTimestamp) /
    rtcStats.requestsSent;

  console.log(`Average time between ICE connectivity checks: ${elapsed} ms.`);
}
```

The code begins by looking at `rtcStats` to see if its `type` is `candidate-pair`.
If it is, then we know that `rtcStats` is in fact an `RTCIceCandidatePairStats` object.
We can then compute the average time elapsed between STUN connectivity checks and log that information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCIceCandidatePairStats. Licence: CC BY-SA 2.5, code examples CC0.
