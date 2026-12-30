# IntegrityViolationReport: Description

Integrity Policy violations are reported when a document attempts to load a resource that does not meet the [Subresource Integrity](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Subresource_Integrity) guarantees of a policy set using either the `Integrity-Policy` or `Integrity-Policy-Report-Only` HTTP headers.

Specifically, a report is sent when a document attempts to load a `<script>` resource (or other [request destination](https://developer.mozilla.org/en-US/docs/Web/API/Request/destination) listed in the policy) that does not have valid integrity metadata, or to make a request in [no-cors](https://developer.mozilla.org/en-US/docs/Web/API/Request/mode#no-cors) mode.

You can monitor for integrity violation reports within the page that sets the policy using the [Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API).
To do this you create a `ReportingObserver` object to listen for reports, passing a callback method and an (optional) `options` property specifying the types of reports that you want to report on.
The callback method is then called with reports of the requested types, passing a report object.
For integrity violations, the object will be an `IntegrityViolationReport` instance (which has the [`type`](#type) property set to `"integrity-violation"`).

The structure of a typical report is shown below.
Note that we can see the URL of both the page that had its policy violated (`url`), the document that attempted to load the resource (`body.documentURL`), and the resource that was blocked from loading (`body.blockedURL`).
We can also see that the report was due to loading a script, and that it was triggered by a violation that was enforced (and not just reported).

```json
{
  "type": "integrity-violation",
  "url": "https://url-of-page-attempting-to-load-resource-in-violation",
  "body": {
    "documentURL": "https://localhost:8443/",
    "blockedURL": "https://url-of-blocked-resource.js",
    "destination": "script",
    "reportOnly": false
  }
}
```

Violation reports may also be sent as a JSON array of report objects in a `POST` request to one or more configured [reporting server endpoints](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints).
Reporting server endpoint names are specified in the [`endpoints` list](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Integrity-Policy#endpoints) when setting `Integrity-Policy` or `Integrity-Policy-Report-Only`.
Valid endpoint names and their mapping to a particular URL are defined using the `Reporting-Endpoints` header.

The structure of each server report object is almost exactly the same as `IntegrityViolationReport`, except that it additionally includes `age` and `user_agent` fields.

```json
[
  {
    "age": 176279,
    "body": {
      "documentURL": "https://localhost:8443/",
      "blockedURL": "https://url-of-blocked-resource.js",
      "destination": "script",
      "reportOnly": false
    },
    "type": "integrity-violation",
    "url": "https://url-of-page-attempting-to-load-resource-in-violation",
    "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36"
  }
]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IntegrityViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
