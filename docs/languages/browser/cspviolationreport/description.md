# CSPViolationReport: Description

CSP violation reports may be created when a webpage attempts to load a resource that violates a [CSP](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) set using the `Content-Security-Policy` or `Content-Security-Policy-Report-Only` HTTP headers.

You can monitor for CSP violation reports within the page that sets the policy using the [Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API).
To do this you create a `ReportingObserver` object to listen for reports, passing a callback method and an (optional) `options` property specifying the types of reports that you want to report on.
The callback method is then called with reports of the requested types, passing a report object.
For CSP violations, the object will be a `CSPViolationReport` instance (which has the [`type`](#type) property set to `"csp-violation"`).

The structure of a typical report is shown below.
Note that we can see the URL of both the page that had its policy violated (`url`), the document that attempted to load the resource (`body.documentURL`) and the resource that was blocked from loading (`body.blockedURL`).
We can also see that the violation was caused by the page attempting to load a script element with a source from another origin, which violated the `body.originalPolicy`, and that the violation was enforced (and not just reported).

```json
{
  "type": "csp-violation",
  "url": "https://url-of-page-enforcing-policy",
  "body": {
    "sourceFile": null,
    "lineNumber": null,
    "columnNumber": null,
    "documentURL": "https://url-of-document-attempting-to-load-resource-in-violation",
    "referrer": "",
    "blockedURL": "https://url-of-blocked-resource.js",
    "effectiveDirective": "script-src-elem",
    "originalPolicy": "default-src 'self';",
    "sample": "",
    "disposition": "enforce",
    "statusCode": 200
  }
}
```

Violation reports may also be sent as a JSON object in a `POST` request to one or more configured [reporting server endpoints](https://developer.mozilla.org/en-US/docs/Web/API/Reporting_API#reporting_server_endpoints).
Reporting server endpoint names are specified in the [`report-to`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/report-to) policy directive of the `Content-Security-Policy` or `Content-Security-Policy-Report-Only` header.
Valid endpoint names and their mapping to a particular URL are defined using the `Reporting-Endpoints` header.

> [!NOTE]
> CSP violation reports sent by the Reporting API, when an endpoint is specified using the CSP [`report-to`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/report-to) directive, are similar (but not identical) to the "CSP report" [JSON objects](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/report-uri#violation_report_syntax) sent when endpoints are specified using the [`report-uri`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/report-uri) directive.
> The Reporting API and `report-to` directive are intended to replace the older report format and the `report-uri` directive.

The structure of the server report is almost exactly the same as `CSPViolationReport`, except that it additionally includes `age` and `user_agent` fields.

```json
{
  "age": "176279",
  "type": "csp-violation",
  "url": "https://url-of-page-enforcing-policy",
  "body": {
    "sourceFile": null,
    "lineNumber": null,
    "columnNumber": null,
    "documentURL": "https://url-of-document-attempting-to-load-resource-in-violation",
    "referrer": "",
    "blockedURL": "https://url-of-blocked-resource.js",
    "effectiveDirective": "script-src-elem",
    "originalPolicy": "default-src 'self';",
    "sample": "",
    "disposition": "enforce",
    "statusCode": 200
  },
  "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36"
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSPViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
