# Intl.Locale: Description

The **`Intl.Locale`** object was created to allow for easier manipulation of Unicode locales. Unicode represents locales with a string, called a _locale identifier_. The locale identifier consists of a _language identifier_ and _extension tags_. Language identifiers are the core of the locale, consisting of _language_, _script_, _region_, and _variants_ subtags. Additional information about the locale is stored in the optional _extension tags_. Extension tags hold information about locale aspects such as calendar type, clock type, and numbering system type.

Traditionally, the Intl API used strings to represent locales, just as Unicode does. This is a simple and lightweight solution that works well. Adding a Locale class, however, adds ease of parsing and manipulating the language, script, and region, as well as extension tags. The following properties of `Intl.Locale` correspond to Unicode locale identifier subtags:

| Property                                                     | Corresponding subtag               |
| ------------------------------------------------------------ | ---------------------------------- |
| `language`               | Language ID, first part            |
| `script`                   | Language ID, part after `language` |
| `region`                   | Language ID, part after `script`   |
| `variants`               | Language ID, part after `region`   |
| `calendar`               | `ca` (extension)                   |
| `caseFirst`             | `kf` (extension)                   |
| `collation`             | `co` (extension)                   |
| `firstDayOfWeek`   | `fw` (extension)                   |
| `hourCycle`             | `hc` (extension)                   |
| `numberingSystem` | `nu` (extension)                   |
| `numeric`                 | `kn` (extension)                   |

The information above generally follows the input given when the `Locale` object is constructed (except for certain canonicalizations), without looking up the locale's default preferences. The `Intl.Locale` object additionally provides some methods that return information about the locale's real-world information, such as available calendars, collations, and numbering systems.

### Region preferences

The `getCalendars()`, `getHourCycles()`, and `getWeekInfo()` methods return date/time conventions, which depend on the locale's region (and sometimes language; for example, English Canada `en-CA` and French Canada `fr-CA` may have different conventions). The region is decided as follows:

- A valid `rg` extension subtag, if present, is consulted first. The value is a region code followed by 1–4 alphanumeric characters. The `Intl` parser doesn't care about the suffix characters, but per Unicode, it should be `"zzzz"` to designate an entire region, or a [subdivision ID](https://github.com/unicode-org/cldr/blob/main/common/validity/subdivision.xml). For example, the tags `"en-US-u-rg-gbzzzz"` or `"en-US-u-rg-gbsct"` (`gbsct` designates the Scotland subdivision) cause most localization methods to select American English and US conventions, but the three date/time convention methods consult UK conventions instead.
- If `rg` is not present, is invalid, or its specified region doesn't provide conventions data, the region subtag is used if present. This should be the most common case, like `en-US` for the US, `zh-CN` for China, etc.
- If the region subtag is not present, the `sd` extension subtag is used if present and valid. It follows the same grammar as the `rg` extension subtag. Per Unicode, it should be a subdivision ID that is consistent with the region subtag if present. For `Intl` purposes, however, you generally wouldn't need `sd` if you already have a region, because the region takes priority anyway. For example, the tag `"en-u-sd-gbsct"` causes most localization methods to select American English and US conventions (`en` is usually treated as `en-US`), but the three date/time convention methods consult UK conventions instead.
- If the `sd` extension is not present or is invalid, the [most likely region](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/Locale/maximize) of the locale is used, falling back to the world region (`"001"`).

Compare the following examples:

```js
new Intl.Locale("en").getHourCycles(); // ["h12"]; US convention

new Intl.Locale("en-GB").getHourCycles(); // ["h23"]; UK convention
new Intl.Locale("en-u-rg-gbzzzz").getHourCycles(); // ["h23"]
new Intl.Locale("en-u-sd-gbsct").getHourCycles(); // ["h23"]

new Intl.Locale("en-US-u-rg-gbzzzz").getHourCycles(); // ["h23"]
new Intl.Locale("en-US-u-sd-gbsct").getHourCycles(); // ["h12"]
```

Neither `rg` nor `sd` is surfaced by any `Intl.Locale` property and cannot be customized by a constructor option. The values returned by these methods may also be affected by other extension subtags, as documented in their respective pages.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/Locale. Licence: CC BY-SA 2.5, code examples CC0.
