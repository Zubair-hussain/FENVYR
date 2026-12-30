# COEPViolationReport: Description

A document's policies for loading and embedding cross-origin resources that are requested in `no-cors` mode are configured and enforced using the `Cross-Origin-Embedder-Policy` HTTP header, and may also be reported but not enforced using the `Cross-Origin-Embedder-Policy-Report-Only` header.

COEP policy violations may be reported whenever a policy set by those headers blocks (or would block) the loading of a resource.

You can monitor for COEP violation reports within the page that sets the policy using the [Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API).
To do this you create a `ReportingObserver` object to listen for reports, passing a callback method and an (optional) `options` property specifying the types of reports that you want to report on.
The callback method is then called with reports of the requested types, passing a report object.
For COEP violations, the object will be a `COEPViolationReport` (which has the [`type`](#type) property set to `"coep"`).

The structure of a typical report is shown below.
Note that we can see the URL of both the page that had its policy violated (`url`) and the resource that was blocked from loading (`body.blockedURL`).
We can also see that the report was triggered by a `corp` violation, and from the `body.disposition` that it was enforced (and not just reported).

```json
{
  "type": "coep",
  "url": "https://url-of-page-attempting-to-load-resource-in-violation",
  "body": {
    "type": "corp",
    "blockedURL": "https://url-of-blocked-resource",
    "destination": "image",
    "disposition": "enforce"
  }
}
```

Violation reports may also be sent as a JSON object in a `POST` to a configured [reporting server endpoint](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints).
The reporting server endpoint name is specified in the [`report-to`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy#report-to_endpoint_name) policy directive of the `Cross-Origin-Embedder-Policy` or `Cross-Origin-Embedder-Policy-Report-Only` header.
Valid endpoint names and their mapping to a particular URL are defined using the `Reporting-Endpoints` header.

The structure of the server report is almost exactly the same as `COEPViolationReport`, except that it additionally includes `age` and `user_agent` fields.

```json
[
  {
    "age": 967132,
    "body": {
      "blockedURL": "https://url-of-resource-that-was-blocked",
      "destination": "image",
      "disposition": "enforce",
      "type": "corp"
    },
    "type": "coep",
    "url": "https://url-of-document-that-generated-report",
    "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36"
  }
]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/COEPViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
