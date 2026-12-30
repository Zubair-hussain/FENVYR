# `<script type="speculationrules">` HTML attribute value: Description

A `<script type="speculationrules">` element must contain a valid JSON structure that defines speculation rules. The following examples show separate prefetch and prerender rules:

```html
<script type="speculationrules">
  {
    "prefetch": [
      {
        "urls": ["next.html", "next2.html"],
        "requires": ["anonymous-client-ip-when-cross-origin"],
        "referrer_policy": "no-referrer"
      }
    ]
  }
</script>
```

```html
<script type="speculationrules">
  {
    "prerender": [
      {
        "where": { "href_matches": "/next" },
        "eagerness": "eager"
      }
    ]
  }
</script>
```

### Speculation rules JSON representation

The JSON structure contains one or more fields at the top level, each one representing an action to define speculation rules for. At present, the supported actions are:

- `"prefetch"` (optional)
  - : Rules for potential future navigations that should have their associated document response body downloaded, leading to significant performance improvements when those documents are navigated to. Note that none of the subresources referenced by the page are downloaded.
- `"prerender"` (optional) (experimental)
  - : Rules for potential future navigations that should have their associated documents fully downloaded, rendered, and loaded into an invisible tab. This includes loading all subresources, running all JavaScript, and even loading subresources and performing data fetches started by JavaScript. When those documents are navigated to, navigation will be instant, leading to major performance improvements.

> [!NOTE]
> Consult the [Speculation Rules API](https://developer.mozilla.org/en-US/docs/Web/API/Speculation_Rules_API) main page for full details on how to use prefetch and prerender effectively.

Each action field contains an array, which in turn contains one or more objects. Each object contains a single rule defining a set of URLs and related parameters.

Each object can contain the following properties:

- `"source"`
  - : A string indicating the source of the URLs to which the rule applies. This is optional because the value can always be inferred from other properties.

    This can be one of:
    - `"document"`
      - : Specifies that the URLs will be matched from navigation links in the associated document (as defined in `<a>` and `<area>` elements), based on the conditions described by a `"where"` key. Note that the presence of a `"where"` key implies `"source": "document"`, so it is optional.
    - `"list"`
      - : Specifies that the URLs will come from a list, specified in the `"urls"` key. Note that the presence of a `"urls"` key implies `"source": "list"`, so it is optional.

- `"urls"`
  - : An array of strings representing a list of URLs to apply the rule to. These can be absolute or relative URLs. Relative URLs will be parsed relative to the document base URL (if inline in a document) or relative to the external resource URL (if externally fetched). `"urls"` and `"where"` cannot both be set in the same rule.

- `"where"`
  - : An object representing the conditions by which the rule matches URLs contained in the associated document. Effectively, the `"where"` object represents a test that is performed on every link on the page to see whether the speculation rule is applied to it. `"where"` and `"urls"` cannot both be set in the same rule.

    This object can contain exactly one of the following properties:
    - `"href_matches"`
      - : A string containing a URL pattern, or an array containing multiple URL pattern strings, which follow the standard [URL Pattern API syntax](https://developer.mozilla.org/en-US/docs/Web/API/URL_Pattern_API). Links in the document whose URLs match the pattern(s) will have the rule applied.
    - `"relative_to"`
      - : In the case of an `"href_matches"` condition, this can specify where you want that condition to be matched relative to. This works in exactly the same way as the [rule-level `"relative_to"` key](#relative_to_2), except that it only affects a single `"href_matches"` condition inside a `"where"` key.
    - `"selector_matches"`
      - : A string containing a [CSS selector](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Selectors), or an array containing multiple CSS selectors. Links in the document matched by those selectors will have the rule applied.
    - `"and"`
      - : An array containing one or more objects containing conditions (`"href_matches"`, `"selector_matches"`, `"and"`, `"not"`, or `"or"`), all of which must match for the rule to be applied to them.
    - `"not"`
      - : An object containing one condition (`"href_matches"`, `"selector_matches"`, `"and"`, `"not"`, or `"or"`) which, if it matches, will _not_ have the rule applied to it. All links that _do not_ match the condition _will_ have the rule applied.
    - `"or"`
      - : An array containing one or more objects containing conditions (`"href_matches"`, `"selector_matches"`, `"and"`, `"not"`, or `"or"`), any of which can match for the rule to be applied to them.

    `"where"` conditions can be nested multiple levels deep to create complex conditions, or you can choose to split them into separate rules to keep them simple. See [where examples](#where_syntax_examples) for more explanation, and multiple examples of use.

- `"eagerness"`
  - : A string providing a hint to the browser as to how eagerly it should prefetch/prerender link targets to balance performance advantages against resource overheads. Possible values are:
    - `"immediate"`
      - : The author thinks the link is very likely to be followed, and/or the document may take significant time to fetch. Prefetch/prerender should start as soon as possible, subject only to considerations such as user preferences and resource limits.
    - `"eager"`
      - : The author wants to prefetch/prerender a large number of navigations, as early as possible. Prefetch/prerender should start on any slight suggestion that a link may be followed. For example, the user could move their mouse cursor towards the link, hover/focus it for a moment, or pause scrolling with the link in a prominent place.
    - `"moderate"`
      - : The author is looking for a balance between `eager` and `conservative`. Prefetch/prerender should start when there is a reasonable suggestion that the user will follow a link in the near future. For example, the user could scroll a link into the viewport and hover/focus it for some time.
    - `"conservative"`
      - : The author wishes to get some benefit from speculative loading with a fairly small tradeoff of resources. Prefetch/prerender should start only when the user is starting to click on the link, for example on `mousedown` or `pointerdown`.

    If `"eagerness"` is not explicitly specified, list (`"urls"`) rules default to `immediate` and document (`"where"`) rules default to `conservative`. The browser takes this hint into consideration along with its own heuristics, so it may select a link that the author has hinted as less eager than another, if the less eager candidate is considered a better choice.

- `"expects_no_vary_search"` (experimental)
  - : A string providing a hint to the browser as to what `No-Vary-Search` header value will be set on responses for documents that it is receiving prefetch/prerender requests for. The browser can use this to determine ahead of time whether it is more useful to wait for an existing prefetch/prerender to finish, or start a new fetch request when the speculation rule is matched. See the [`"expects_no_vary_search"` example](#expects_no_vary_search_example) for more explanation of how this can be used.

- `"form_submission"` (experimental) (not standard)
  - : A boolean value.
    When `true`, matching URLs are prerendered for a form submission navigation.
    Defaults to `false`, in which case a form submission can't activate the prerender.
    Note that an ordinary navigation to the same URL, such as a link click, won't display the prerendered page.

    A typical use is prerendering results pages for searches from a `GET` search form, such as `/search.html?q=cats`. See [Prerendering search form submissions](#prerendering_search_form_submissions) for examples.

    Preparing the prerender as a form submission means the browser's form submission checks also apply to it.
    For example, if the page's CSP [`form-action`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/form-action) directive blocks the form's target URL, the browser doesn't waste resources prerendering a page the form can never navigate to.

    There are some limitations on `"form_submission"` usage:

    - The `form_submission` field is only relevant to `"prerender"` actions. If a rule in the `"prefetch"` array includes `"form_submission"`, the browser ignores that rule.
    - Prerenders are always fetched with `GET`, so a `POST` form submission to a matching URL loads normally.

    [`"document"`](#document) rules only match links, and a form's submission URL isn't known until the user fills in the form, so form submission speculations normally use [`"list"`](#list) rules, which give each URL explicitly.
    You can include the rule in the page's HTML for predictable values, such as popular search terms.
    You can also add it with JavaScript when a submission looks likely, for example, when the user pauses typing in a search box or hovers over the submit button.
    The browser has no built-in way to tell when a form is about to be submitted, so the page decides when to apply the rule.

- `"referrer_policy"`
  - : A string representing a specific referrer policy string to use when requesting the URLs specified in the rule — see [`Referrer-Policy`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Referrer-Policy) for possible values. The purpose of this is to allow the referring page to set a stricter policy specifically for the speculative request than the policy the page already has set (either by default, or by using `Referrer-Policy`).

    > [!NOTE]
    > A cross-site prefetch requires a referrer policy that is at least as strict as the default `"strict-origin-when-cross-origin"` value — so `"strict-origin-when-cross-origin"`, `"same-origin"`, `"strict-origin"`, or `"no-referrer"`. A laxer policy set in the speculation rules will override a stricter policy set on the referring page as long as it is still sufficiently strict for the cross-site case.

    > [!NOTE]
    > In the case of document rules, the matched link's specified referrer policy (e.g., using the [`referrerpolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#referrerpolicy) attribute) will be used, unless the rule specifies a policy that overrides it.

- `"relative_to"`
  - : A string specifying where you want links matched by URL to be matched relative to. The value can be one of:
    - `document`
      - : URLs should be matched relative to the document on which speculation rules are being set.
    - `ruleset`
      - : URLs should be matched relative to the file in which the rules are specified. This is the default value.

    This key setting is only relevant for rules defined in an external file (set using the `Speculation-Rules` header). When rules are specified inside the same document they are being set for (i.e., in an inline `<script>` element), it makes no difference.

- `"requires"` (experimental)
  - : An array of strings representing capabilities of the browser parsing the rule, which must be available if the rule is to be applied to the specified URLs.

    > [!WARNING]
    > Prefetches will automatically fail in browsers that cannot meet a specified requirement, even if they support the [Speculation Rules API](https://developer.mozilla.org/en-US/docs/Web/API/Speculation_Rules_API).

    Possible values are:
    - `"anonymous-client-ip-when-cross-origin"`
      - : (prefetch-only) Specifies that the rule matches only if the user agent can prevent the client IP address from being visible to the origin server if a cross-origin prefetch request is issued. Exactly how this works is dependent on browser implementation specifics. For example:
        - Chrome's implementation hides the IP address using a Google-owned proxy; therefore, by default, it only works for Google-controlled referrers (since in that case, sending the URLs of the destination to Google is not an additional privacy leak). When used on a non-Google-owned site, rules that include this will only match for users who turn on "Enhanced preloading" in `chrome://settings/preloading`.
        - Other Chromium-based browsers will have to provide their own solutions. Thorough testing in all target browsers is advised.
        - A future Safari implementation may use something along the lines of [iCloud Private Relay](https://support.apple.com/en-us/102602).
        - A future Firefox implementation might use something based on the [Mozilla VPN](https://www.mozilla.org/en-US/products/vpn/) product.

- `"tag"`
  - : A string used to identify a rule or ruleset. This will be included in the `Sec-Speculation-Tags` request header for any speculations covered by that rule.

- `"target_hint"` (experimental)
  - : A string indicating where the page expects the prerendered content to be activated.
    The directive is not supported for prefetch speculations.
    Allowed values are:
    - `"target_hint": "_blank"`
      - : Open rerendered content in a new page.
    - `"target_hint": "_self"`
      - : Open rerendered content in the current page.
        This is the default, if not specified.

> [!NOTE]
> As speculation rules use a `<script>` element, they need to be explicitly allowed in the [`Content-Security-Policy`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy) [`script-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/script-src) directive if the site includes it. This is done by adding the `"inline-speculation-rules"` value along with a hash- or nonce-source.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/script/type/speculationrules. Licence: CC BY-SA 2.5, code examples CC0.
