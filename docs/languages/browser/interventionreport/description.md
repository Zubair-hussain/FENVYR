# InterventionReport: Description

An intervention report may be generated when usage of a feature in a web document has been blocked by the browser for reasons such as security, performance, or user annoyance.
For example, an advertisement can trigger a [Heavy Ad Intervention](https://developer.chrome.com/docs/web-platform/heavy-ads-intervention) (developer.chrome.com) if it slows page responsiveness or otherwise affects the user experience.

You can monitor for intervention reports within the page in which they are triggered using the [Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API).
To do this you create a `ReportingObserver` object to listen for reports, passing a callback method and an (optional) options property specifying the types of reports that you want to report on.
The callback method is then called with reports of the requested types, passing a report object.
For intervention reports, the object will be an `InterventionReport` instance (which has the [`type`](#type) property set to `"intervention"`).

A typical intervention report is shown below (copied from the specification).
Note that `url` represents the original page that was loaded, while `body.sourceFile`, `body.lineNumber` and `body.columnNumber` indicate the specific location of the API call that triggered the intervention.

```json
{
  "type": "intervention",
  "url": "https://example.com/",
  "body": {
    "id": "audio-no-gesture",
    "message": "A request to play audio was blocked because it was not triggered by user activation (such as a click).",
    "sourceFile": "https://example.com/index.js",
    "lineNumber": 1234,
    "columnNumber": 42
  }
}
```

Intervention reports are also sent as a JSON object in a `POST` request to the [reporting server endpoint](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints) named `"default"`, if it is defined.
The reporting server endpoint and its mapping to a particular URL are set using the `Reporting-Endpoints` header.

The structure of the server report is almost exactly the same as `InterventionReport`, except that it additionally includes `age` and `user_agent` fields.

```json
{
  "type": "intervention",
  "age": 27,
  "url": "https://example.com/",
  "user_agent": "Mozilla/5.0 (X11; Linux x86_64; rv:60.0) Gecko/20100101 Firefox/60.0",
  "body": {
    "id": "audio-no-gesture",
    "message": "A request to play audio was blocked because it was not triggered by user activation (such as a click).",
    "sourceFile": "https://example.com/index.js",
    "lineNumber": 1234,
    "columnNumber": 42
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/InterventionReport. Licence: CC BY-SA 2.5, code examples CC0.
