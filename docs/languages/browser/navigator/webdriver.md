# Navigator: webdriver property

The **`webdriver`** read-only property
of the `navigator` interface indicates whether the user agent is
controlled by automation.

It defines a standard way for co-operating user agents to inform the document that it
is controlled by [WebDriver](https://developer.mozilla.org/en-US/docs/Web/WebDriver), for example, so that
alternate code paths can be triggered during automation.

The `navigator.webdriver` property is true when in:

- Chrome
  - : The `--enable-automation` or `--headless` flag is used, or the
    `--remote-debugging-port` flag specifying port 0 is used.
- Firefox
  - : The `marionette.enabled` preference or `--marionette` flag is
    passed.

## Value

A `Boolean`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/webdriver. Licence: CC BY-SA 2.5, code examples CC0.
