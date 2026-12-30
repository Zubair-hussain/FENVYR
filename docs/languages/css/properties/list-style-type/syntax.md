# `list-style-type` CSS property: Syntax

```css
/* Partial list of types */
list-style-type: disc;
list-style-type: circle;
list-style-type: square;
list-style-type: decimal;
list-style-type: georgian;
list-style-type: trad-chinese-informal;
list-style-type: kannada;

/* <string> value */
list-style-type: "-";

/* Identifier matching an @counter-style rule */
list-style-type: custom-counter-style;

/* Keyword value */
list-style-type: none;

/* Global values */
list-style-type: inherit;
list-style-type: initial;
list-style-type: revert;
list-style-type: revert-layer;
list-style-type: unset;
```

The `list-style-type` property may be defined as any one of:

- a `<custom-ident>` value,
- a `symbols()` value,
- a `<string>` value, or
- the keyword `none`.

Note that:

- Some types require a suitable font installed to display as expected.
- The `cjk-ideographic` is identical to `trad-chinese-informal`; it exists for legacy reasons.

### Values

- `&lt;custom-ident&gt;`
  - : An identifier matching the value of a `@counter-style` or one of the predefined styles:
- `symbols()`
  - : Defines an anonymous style of the list.
- `&lt;string&gt;`
  - : The specified string will be used as the item's marker.
- `none`
  - : No item marker is shown.
- `disc`
  - : A filled circle (default value).
- `circle`
  - : A hollow circle.
- `square`
  - : A filled square.
- `decimal`
  - : Decimal numbers, beginning with 1.
- `cjk-decimal`
  - : Han decimal numbers.
- `decimal-leading-zero`
  - : Decimal numbers, padded by initial zeros.
- `lower-roman`
  - : Lowercase roman numerals.
- `upper-roman`
  - : Uppercase roman numerals.
- `lower-greek`
  - : Lowercase classical Greek.
- `lower-alpha`, `lower-latin`
  - : Lowercase ASCII letters.
- `upper-alpha`, `upper-latin`
  - : Uppercase ASCII letters.
- `arabic-indic`, `-moz-arabic-indic`
  - : Arabic-Indic numbers.
- `armenian`
  - : Traditional Armenian numbering.
- `bengali`, `-moz-bengali`
  - : Bengali numbering.
- `cambodian`/`khmer`
  - : Cambodian/Khmer numbering.
- `cjk-earthly-branch`, `-moz-cjk-earthly-branch`
  - : Han "Earthly Branch" ordinals.
- `cjk-heavenly-stem`, `-moz-cjk-heavenly-stem`
  - : Han "Heavenly Stem" ordinals.
- `cjk-ideographic`
  - : Identical to `trad-chinese-informal`.
- `devanagari`, `-moz-devanagari`
  - : Devanagari numbering.
- `ethiopic-numeric`
  - : Ethiopic numbering.
- `georgian`
  - : Traditional Georgian numbering.
- `gujarati`, `-moz-gujarati`
  - : Gujarati numbering.
- `gurmukhi`, `-moz-gurmukhi`
  - : Gurmukhi numbering.
- `hebrew`
  - : Traditional Hebrew numbering.
- `hiragana`
  - : Dictionary-order hiragana lettering.
- `hiragana-iroha`
  - : [Iroha-order](https://en.wikipedia.org/wiki/Iroha) hiragana lettering.
- `japanese-formal`
  - : Japanese formal numbering to be used in legal or financial documents. The kanjis are designed so that they can't be modified to look like another correct one.
- `japanese-informal`
  - : Japanese informal numbering.
- `kannada`, `-moz-kannada`
  - : Kannada numbering.
- `katakana`
  - : Dictionary-order katakana lettering.
- `katakana-iroha`
  - : [Iroha-order](https://en.wikipedia.org/wiki/Iroha) katakana lettering.
- `korean-hangul-formal`
  - : Korean hangul numbering.
- `korean-hanja-formal`
  - : Formal Korean Han numbering.
- `korean-hanja-informal`
  - : Korean hanja numbering.
- `lao`, `-moz-lao`
  - : Laotian numbering.
- `lower-armenian`
  - : Lowercase Armenian numbering.
- `malayalam`, `-moz-malayalam`
  - : Malayalam numbering.
- `mongolian`
  - : Mongolian numbering.
- `myanmar`, `-moz-myanmar`
  - : Myanmar (Burmese) numbering.
- `oriya`, `-moz-oriya`
  - : Oriya numbering.
- `persian`, `-moz-persian`
  - : Persian numbering.
- `simp-chinese-formal`
  - : Simplified Chinese formal numbering.
- `simp-chinese-informal`
  - : Simplified Chinese informal numbering.
- `tamil`, `-moz-tamil`
  - : Tamil numbering.
- `telugu`, `-moz-telugu`
  - : Telugu numbering.
- `thai`, `-moz-thai`
  - : Thai numbering.
- `tibetan`
  - : Tibetan numbering.
- `trad-chinese-formal`
  - : Traditional Chinese formal numbering.
- `trad-chinese-informal`
  - : Traditional Chinese informal numbering.
- `upper-armenian`
  - : Traditional uppercase Armenian numbering.
- `disclosure-open`
  - : Symbol indicating that a disclosure widget such as `<details>` is opened.
- `disclosure-closed`
  - : Symbol indicating that a disclosure widget, like `<details>` is closed.

Refer to the [All list style types](#all_list_style_types) example to see the above values in action. Details of all the available counter styles used by various cultures around the world can be found in [Ready-made Counter Styles](https://w3c.github.io/predefined-counter-styles/).

### Non-standard extensions

Mozilla (Firefox) supports a few predefined types with a `-moz-` prefix.

- `ethiopic-halehame`: `-moz-ethiopic-halehame`
- `ethiopic-halehame-am`: `-moz-ethiopic-halehame-am`
- `ethiopic-halehame-ti-er`: `-moz-ethiopic-halehame-ti-er`
- `ethiopic-halehame-ti-et`: `-moz-ethiopic-halehame-ti-et`
- `ethiopic-numeric`: `-moz-ethiopic-numeric`
- `hangul`: `-moz-hangul`
- `hangul-consonant`: `-moz-hangul-consonant`
- `urdu`: `-moz-urdu`

See the [compatibility table](#browser_compatibility) to check which browsers support which extension.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/list-style-type. Licence: CC BY-SA 2.5, code examples CC0.
