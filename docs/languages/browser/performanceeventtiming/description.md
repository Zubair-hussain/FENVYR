# PerformanceEventTiming: Description

This API enables visibility into slow events by providing event timestamps and duration for certain event types ([see below](#events_exposed)). For example, you can monitor the time between a user action and the start of its event handler, or the time an event handler takes to run.

This API is particularly useful for measuring the Interaction to Next Paint (INP): the longest time (minus some outliers) from the point when a user interacts with your app to the point until the browser was actually able to respond to that interaction.

You typically work with `PerformanceEventTiming` objects by creating a `PerformanceObserver` instance and then calling its [`observe()`](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceObserver/observe) method, passing in `"event"` or `"first-input"` as the value of the [`type`](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceEntry/entryType) option. The `PerformanceObserver` object's callback will then be called with a list of `PerformanceEventTiming` objects which you can analyze. See the [example below](#getting_event_timing_information) for more.

By default, `PerformanceEventTiming` entries are exposed when their `duration` is 104ms or greater. Research suggests that user input that is not handled within 100ms is considered slow and 104ms is the first multiple of 8 greater than 100ms (for security reasons, this API is rounded to the nearest multiple of 8ms).
However, you can set the `PerformanceObserver` to a different threshold using the `durationThreshold` option in the [`observe()`](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceObserver/observe) method.

Note that entries are buffered only when their `duration` is 104ms or more, and setting `durationThreshold` doesn't change this.
The `"first-input"` entry is an exception: it is reported even if its `duration` is below the threshold, and it is buffered even if its `duration` is below 104ms.

### Events exposed

The following event types are exposed by the Event Timing API:

<table>
  <tbody>
    <tr>
      <th scope="row">Click events</th>
      <td>
        `auxclick`,
        `click`,
        `contextmenu`,
        `dblclick`
      </td>
    </tr>
    <tr>
      <th scope="row">Composition events</th>
      <td>
        `compositionend`,
        `compositionstart`,
        `compositionupdate`
      </td>
    </tr>
    <tr>
      <th scope="row">Drag &amp; drop events</th>
      <td>
        `dragend`,
        `dragenter`,
        `dragleave`,
        `dragover`,
        `dragstart`,
        `drop`
      </td>
    </tr>
    <tr>
      <th scope="row">Input events</th>
      <td>
        `beforeinput`,
        `input`
      </td>
    </tr>
    <tr>
      <th scope="row">Keyboard events</th>
      <td>
        `keydown`,
        `keypress`,
        `keyup`
      </td>
    </tr>
    <tr>
      <th scope="row">Mouse events</th>
      <td>
        `mousedown`,
        `mouseenter`,
        `mouseleave`,
        `mouseout`,
        `mouseover`,
        `mouseup`
      </td>
    </tr>
    <tr>
      <th scope="row">Pointer events</th>
      <td>
        `pointerover`,
        `pointerenter`,
        `pointerdown`,
        `pointerup`,
        `pointercancel`,
        `pointerout`,
        `pointerleave`,
        `gotpointercapture`,
        `lostpointercapture`
      </td>
    </tr>
    <tr>
      <th scope="row">Touch events</th>
      <td>
        `touchstart`,
        `touchend`,
        `touchcancel`
      </td>
    </tr>
  </tbody>
</table>

Note that the following events are not included in the list because they are continuous events and no meaningful event counts or performance metrics can be obtained at this point: `mousemove`, `pointermove`,
`pointerrawupdate`, `touchmove`, `wheel`, `drag`.

To get a list of all exposed events, you can also look up keys in the `performance.eventCounts` map:

```js
const exposedEventsList = [...performance.eventCounts.keys()];
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceEventTiming. Licence: CC BY-SA 2.5, code examples CC0.
