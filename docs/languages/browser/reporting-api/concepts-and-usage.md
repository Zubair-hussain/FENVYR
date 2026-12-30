# Reporting API: Concepts and usage

There are several different features and problems on the web platform that generate information useful to web developers when they are trying to fix bugs or improve their websites in other ways. Such information can include:

- [Content Security Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) violations.
- [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy) violations.
- [Integrity-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Integrity-Policy) violations.
- [Cross-Origin-Embedder-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy) violations.
- Deprecated feature usage (when you are using something that will stop working soon in browsers).
- Occurrence of crashes.
- Occurrence of user-agent interventions (when the browser blocks something your code is trying to do because it is deemed a security risk for example, or just plain annoying, like auto-playing audio).

The purpose of the Reporting API is to provide a consistent reporting mechanism that can be used to make such information available to developers in the form of reports represented by JavaScript objects.

Reports can be retrieved via JavaScript reporting observers or sent to a remote server endpoint.
The types of reports and the two reporting approaches are detailed in the sections below.

### Report types

Reports sent to reporting observers are instances of dictionary objects.
These all have `type`, `url`, and `body` properties, where the `type` indicates the type of report, and the `body` is specific to the report type.

Reports sent to reporting endpoints are essentially the same.
The only difference is that server reports are JSON serializations of the objects that have additional `user_agent` and `age` fields.

The following table lists the documented report types, their corresponding report dictionaries, and notes on the violation.
Note that, except for `crash` and `csp-hash` reports, all the listed reports are visible in observers and can be sent to server endpoints.
`crash` reports can't be observed in JavaScript because the observing page has crashed, and `csp-hash` reports are only sent to server endpoints.

| Type                           | Report object                                   | Notes                                                                                      |
| ------------------------------ | ----------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `coep`                         | `COEPViolationReport`              | `Cross-Origin-Embedder-Policy` (COEP) violations                           |
| `coop`                         | `COOPViolationReport`                           | `Cross-Origin-Opener-Policy` (COOP) violations                             |
| `crash`                        | `CrashReport`                      | Browser crash reports                                                                      |
| `csp-hash`                     | None (server only)                              | [CSP hash reports](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP#monitoring_scripts_with_hash_reporting) |
| `csp-violation`                | `CSPViolationReport`               | [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) violations                |
| `deprecation`                  | `DeprecationReport`                | Deprecated features used by the site.                                                      |
| `integrity-violation`          | `IntegrityViolationReport`         | `Integrity-Policy` violations                                              |
| `intervention`                 | `InterventionReport`               | Features blocked by the user agent, such as ads that significantly impact page performance |
| `permissions-policy-violation` | `PermissionsPolicyViolationReport` | `Permissions-Policy` violations                                            |

A list of the types is also is given in the [`options.types`](https://developer.mozilla.org/en-US/docs/Web/API/ReportingObserver/ReportingObserver#types) parameter passed to the `ReportingObserver()` constructor.

### Reporting observers

Reports can be obtained via `ReportingObserver` objects created via JavaScript inside the website you are aiming to get reports on.
This method is not as failsafe as sending reports to the server because any page crash could stop you from retrieving the reports; it is, however, easier to set up, and more flexible.

A `ReportingObserver` object is created using the `ReportingObserver()` constructor, which is passed two parameters:

- A callback function with two parameters — an array of the reports available in the observer's report queue and a copy of the same `ReportingObserver` object, which allows observation to be controlled directly from inside the callback. The callback runs when observation starts.
- An options dictionary that allows you to specify the [types](https://developer.mozilla.org/en-US/docs/Web/API/ReportingObserver/ReportingObserver#types) of reports to collect, and whether reports generated before the observer was created should be observable (`buffered: true`).

Methods are then available on the observer to start collecting reports (`ReportingObserver.observe()`), retrieve the reports currently in the report queue (`ReportingObserver.takeRecords()`), and disconnect the observer so it can no longer collect records (`ReportingObserver.disconnect()`).

### Reporting server endpoints

Reports can also be sent to remote _server endpoints_ by the user agent in a `POST` operation with a `Content-Type` of `application/reports+json`.
Most are serializations of the corresponding dictionary for each [report type](#report_types).
For example, CSP violation reports are a serialization of a `CSPViolationReport` object.
The exception is `csp-hash` reports, which have no corresponding dictionary: their format is described in [Monitoring scripts with hash reporting](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP#monitoring_scripts_with_hash_reporting).

Reports sent to endpoints can be retrieved independently of the running of the websites they relate to, which is useful — a crash for example could bring down a website and stop anything running, but a report could still be obtained to give the developer some clues as to why it happened.

> [!NOTE]
> There is no absolute guarantee of report delivery — a report could still fail to be collected if a serious error occurs.

The `Reporting-Endpoints` HTTP header is used to specify the name and URL for different endpoints that a user-agent has available to it for delivering reports.
The endpoints can then be specified within particular HTTP response headers to indicate the endpoint (or in some cases, endpoints) that associated reports will be delivered to.
Report types that don't have an associated HTTP header, such as `crash`, `deprecation`, and `intervention` reports, will usually send reports to the [`"default"` reporting endpoint](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Reporting-Endpoints#default_reporting_endpoint) (this is just an endpoint named "default" specified using the `Reporting-Endpoints` header).

The mechanisms to specify server endpoints for each report type are listed below:

`coep`

- `report-to` parameter on `Cross-Origin-Embedder-Policy` or `Cross-Origin-Embedder-Policy-Report-Only`

`csp-violation`

- `report-to` directive on `Content-Security-Policy` or `Content-Security-Policy-Report-Only`.

`csp-hash`

- `report-to` directive on `Content-Security-Policy` or `Content-Security-Policy-Report-Only`, when the policy includes a [`'report-sha256'`, `'report-sha384'`, or `'report-sha512'`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy#report-hash_algorithm) keyword.

`integrity-violation`

- [`endpoints`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Integrity-Policy#endpoints) field in `Integrity-Policy` or `Integrity-Policy-Report-Only`

`permissions-policy-violation`

- `report-to` parameter on `Permissions-Policy` or `Permissions-Policy-Report-Only`
- [`"default"` endpoint](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Reporting-Endpoints#default_reporting_endpoint)

`crash`

- `crash-reporting` endpoint
- `default` endpoint.

`deprecation`

- `default` endpoint.

`intervention`

- `default` endpoint.

### Generating reports via WebDriver

The Reporting API spec also defines a Generate Test Report [WebDriver](https://developer.mozilla.org/en-US/docs/Web/WebDriver) extension, which allows you to simulate report generation during automation. Reports generated via WebDriver are observed by any registered `ReportingObserver` objects present in the loaded website. This is not yet documented.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
