# Permission elements: Validation and blocking

One key idea behind the design of permission elements is that they should reflect a user's conscious choice to use the related feature and prevent bad actors from tricking users into activating them, for example, via [clickjacking](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/Clickjacking). Because of this, the browser keeps a record of so-called **blocker** reasons for each rendered element.

- When a permission element has no blocker, it is **valid** and will function as expected.
- When a permission element has a blocker, it is **invalid** and therefore prevented from functioning.

You can query whether a permission element is valid or invalid by checking its DOM objects's `isValid` property. If it is invalid, you can find its blocker in the DOM object's `invalidReason` property; see [invalid reasons](#invalid_reasons).

The DOM object also has a `validationstatuschange` event, which is fired whenever the permission element's validation status changes. This change is reflected in a change to the `invalidReason` property and, if the element has become valid or invalid, also in a change to the `isValid` property.

### Invalid reasons

This section details the possible reasons that an element may have for being invalid. Each reason has a "blocker lifetime", which is one of the following:

- **Permanent**
  - : The element is permanently invalid until the developer updates the code to stop the blocker occurring.
- **Temporary**
  - : The element is invalid until the blocking condition no longer occurs. After that, the temporary blocker will turn into an expiring blocker.
- **Expiring**
  - : The element is invalid for a short period of time, after which it becomes valid again.

The invalid reasons are as follows:

| Reason                                  | Description                                                                                                                                                                                                                                                                                                                                                            |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| illegal_subframe                        | The element is nested inside an `<iframe>` or `<fencedframe>` element (permanent, `<install>` only).                                                                                                                                                                                                                                     |
| illegal_sandbox                         | The element's document has active sandbox restrictions, most likely those imposed by the `Content-Security-Policy` `sandbox` directive given that `<install>` elements cannot be used inside `<iframe>` elements. Currently, any sandbox restriction prevents installation, regardless of which capability it restricts (permanent, `<install>` only). |
| intersection_changed                    | The element is being moved (expiring).                                                                                                                                                                                                                                                                                                                                 |
| intersection_occluded_or_distorted      | The element is rendered completely inside the viewport, but it is obscured in some way, for example rendered behind other content (temporary).                                                                                                                                                                                                                         |
| intersection_out_of_viewport_or_clipped | The element is rendered outside or partially inside the viewport (temporary).                                                                                                                                                                                                                                                                                          |
| recently_attached                       | The element has only recently been attached to the DOM (expiring).                                                                                                                                                                                                                                                                                                     |
| style_invalid                           | The element has some restricted styles applied to it (see [Styling restrictions](#styling_restrictions)) (temporary).                                                                                                                                                                                                                                                  |
| unsuccessful_registration               | Too many elements have been inserted into the same document. The allowed number varies by element and implementation. For example, in Chromium it is 24 for `<install>` elements and 3 for `<geolocation>` elements (temporary).                                                                                                                                       |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Permission_elements. Licence: CC BY-SA 2.5, code examples CC0.
