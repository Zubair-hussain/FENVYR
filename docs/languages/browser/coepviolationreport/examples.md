# COEPViolationReport: Examples

### Using the `ReportingObserver` interface

This example shows how you can obtain COEP violation reports using a `ReportingObserver`.

First consider the case where we have an HTML file hosted on the origin `https://example.com`, which includes an `<img>` element that sets as its source the (cross-origin) resource `some-image.png`.
Since the element does not set the [`crossorigin`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin) attribute, it will be requested in `no-cors` mode.
By default, if `some-image.png` is not served with the `Cross-Origin-Embedder-Policy` header, this request will succeed.

```html
<img src="https://another-example.com/some-image.png" />
```

In order to ensure that the document only loads cross-origin resources that indicate that they are safe to load in our document origin, we can set the `Cross-Origin-Embedder-Policy` header with the [`require-corp`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy#require-corp) directive as shown:

```http
Cross-Origin-Embedder-Policy: require-corp
```

This header enforces that all resources must be served with the `Cross-Origin-Resource-Policy` header and a value of `cross-origin` in order to be loaded into the document's origin (`https://example.com`).
Provided the server hosting `some-image.png` doesn't set the header, we don't need to do anything else to trigger a COEP violation.

To observe violations within the page, we construct a new `ReportingObserver` object to listen for reports with the type `"coep"`, passing a callback that will receive and log the reports.
This code needs to be loaded before the script that causes the violation:

```js
const options = {
  types: ["coep"],
  buffered: true,
};

const observer = new ReportingObserver((reports, observer) => {
  reports.forEach((violation) => {
    console.log(violation);
    console.log(JSON.stringify(violation));
  });
}, options);

observer.observe();
```

Above, we log each violation report object and a JSON-string version of the object, which might look similar to the object below.
Note that the `type` is `"coep"`.

```json
{
  "type": "coep",
  "url": "https://example.com",
  "body": {
    "type": "corp",
    "blockedURL": "https://another-example.com/some-image.png",
    "destination": "image",
    "disposition": "enforce"
  }
}
```

The same report could be generated using `Cross-Origin-Embedder-Policy-Report-Only`, except that the [disposition](#disposition) would be reported as `"reporting"`.

### Sending a report to a reporting endpoint

Configuring a web page to send a COEP report to a [reporting server endpoint](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints) is almost the same as the previous example.
The only difference is that we need to specify a reporting endpoint where we want the reports to be sent, using the `Reporting-Endpoints` response header, and then reference these in the `report-to` parameter when setting the policy.

You can see this below, where we define the endpoint named `coep-endpoint` and then reference it in our policy:

```http
Reporting-Endpoints: coep-endpoint="https://some-example.com/coep"
Cross-Origin-Embedder-Policy: require-corp; report-to="coep-endpoint"
```

The violation report will then be sent as a JSON object in a `POST` to the endpoint referenced by `coep-endpoint`.

The report object has the same structure as returned from the `ReportingObserver` callback except for the addition of `age` and `user_agent` properties.

```json
[
  {
    "age": 717139,
    "body": {
      "blockedURL": "https://another-example.com/some-image.png",
      "destination": "image",
      "disposition": "enforce",
      "type": "corp"
    },
    "type": "coep",
    "url": "https://example.com",
    "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36"
  }
]
```

The same report would be generated if we set `Cross-Origin-Embedder-Policy-Report-Only` in the same way, except that the [disposition](#disposition) would be set to `"reporting"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/COEPViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
