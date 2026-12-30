# Document: ariaNotify() method: Syntax

```js
ariaNotify(announcement)
ariaNotify(announcement, options)
```

### Parameters

- `announcement`
  - : A string specifying the text to be announced.
- `options` (optional)
  - : An options object containing the following properties:
    - `priority`
      - : An enumerated value specifying the priority of the announcement.
        Possible values are:
        - `normal`
          - : The announcement has normal priority.
            It will be spoken after any announcement that a screen reader is currently making.
            This is the default value.
        - `high`
          - : The announcement has high priority.
            It will be spoken immediately, interrupting any announcement that a screen reader is currently making.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/ariaNotify. Licence: CC BY-SA 2.5, code examples CC0.
