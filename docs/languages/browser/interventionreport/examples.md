# InterventionReport: Examples

### Using the `ReportingObserver` interface

To observe intervention reports within the page, we construct a new `ReportingObserver` object to listen for reports with the type `"intervention"`, passing a callback that will receive and log the reports.
This code needs to be loaded before the script that causes the violation:

```js
const options = {
  types: ["intervention"],
  buffered: true,
};

const observer = new ReportingObserver((reports, observer) => {
  reports.forEach((report) => {
    console.log(report);
    console.log(JSON.stringify(report));
  });
}, options);

// Start the observer
observer.observe();
```

The stringified version of the report might look similar to the object below.
Note that the `type` is `"intervention"`.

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

### Sending a report to a reporting endpoint

Configuring a web page to send an intervention report requires that you set a [reporting server endpoint](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints) named "default" using the `Reporting-Endpoints` header.
Below we set the `default` endpoint to `https://example.com/intervention`:

The report will then be sent as a JSON object in a `POST` request to the endpoint whenever an intervention occurs.
It has the same structure as `InterventionReport`, except for the addition of `age` and `user_agent` properties.

```json
[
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
]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/InterventionReport. Licence: CC BY-SA 2.5, code examples CC0.
