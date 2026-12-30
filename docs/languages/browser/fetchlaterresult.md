# FetchLaterResult

> This is experimental.

The **`FetchLaterResult`** interface of the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) is returned by the `Window.fetchLater()` method after a deferred fetch has been created.

It contains a single `activated` property that indicates whether the deferred request has been sent out or not.

After a successful sending, the whole response is ignored — including body and headers — so the response of the deferred fetch is never returned to the `FetchLaterResult` interface.

## Instance properties

- `FetchLaterResult.activated` (read-only) (experimental)
  - : A read-only boolean field that indicates whether the deferred request has been sent out. This is initially set to `false` and will then be updated by the browser once the deferred fetch has been sent.

## Examples

### Defer a `POST` request for around one minute and create a function to check if sent

```js
const result = fetchLater("https://report.example.com", {
  method: "POST",
  body: JSON.stringify(myReport),
  activateAfter: 60000 /* 1 minute */,
});

function checkIfFetched() {
  return result.activated;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FetchLaterResult. Licence: CC BY-SA 2.5, code examples CC0.
