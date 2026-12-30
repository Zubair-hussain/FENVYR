# `quotes` CSS property: Examples

### Default quotes and overrides

This example compares the default quotes provided by the semantic HTML `<q>` element to those we define using the CSS `quotes` property.

#### HTML

```html
<ul>
  <li>
    Default quotes:
    <p lang="ru">
      <q
        >Митч Макконнелл - это человек, который знает о России и ее влиянии
        меньше, чем даже Дональд Трамп, и <q>я ничего не знаю</q>, сказал
        Трамп</q
      >, - писал Раджу.
    </p>
  </li>
  <li class="specialQuotes">
    Defined by <code>quotes</code> property:
    <p lang="ru">
      <q
        >Митч Макконнелл - это человек, который знает о России и ее влиянии
        меньше, чем даже Дональд Трамп, и <q>я ничего не знаю</q>, сказал
        Трамп</q
      >, - писал Раджу.
    </p>
  </li>
</ul>
```

#### CSS

The initial value of `quotes` is [`auto`](#auto). In this example, the first list item has `quotes: auto` set, so it gets the default quotes for the language specified; the same as if no `quotes` property was set. The second list item defines which quotation marks to use for quotes and nested quotes; these quotation marks will be used for descendants of an element with `specialQuotes` class regardless of the language (like any [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute values set).

```css
li {
  quotes: auto;
}

.specialQuotes {
  quotes: "“" "”" "‘" "’";
}
```

#### Result

By default, browsers provide language-specific quotation marks when the `<q>` element is used. If the `quotes` property is defined, the values provided override the browser defaults. As the `quotes` property is inherited, we are setting the `quotes` property on the `<li>` with the `specialQuotes` class, while the quotes are applied to the `<q>` elements.

Note that each open-quote and close-quote is replaced by one of the strings from the value of quotes, based on the depth of nesting.

### Auto quotes

This example demonstrates how quoting works natively with `auto`, the initial value of `quotes`.

#### HTML

```html
<ul>
  <li lang="fr">
    <q>Ceci est une citation française.</q>
  </li>
  <li lang="ru">
    <q>Это русская цитата</q>
  </li>
  <li lang="de">
    <q>Dies ist ein deutsches Zitat</q>
  </li>
  <li lang="en">
    <q>This is an English quote.</q>
  </li>
</ul>
```

#### CSS

```css
q {
  quotes: auto;
}
li:not(:last-of-type) {
  border-bottom: 1px solid;
}
```

```css
li {
  padding: 0.5em 0;
}
```

#### Result

Note that the [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute was placed on an ancestor of the `<q>`, not the `<q>` itself. If a quotation is in a different language than the surrounding text, it is customary to quote the text with the quote marks of the language of the surrounding text, not the language of the quotation itself.

### With generated content

In this example, instead of using the `<q>` element, we are adding quotation marks to the `::before` and `::after` pseudo-elements before and after the content of each element with a specific class name.

#### HTML

```html
<p>
  <span class="quote">I should be using quotes</span>, I thought,
  <span class="quote"
    >But why use semantic HTML elements when I can add classes to
    <span class="quote">ALL THE THINGS!</span>?
  </span>
</p>
```

#### CSS

```css
.quote {
  quotes: '"' '"' "'" "'";
}
.quote::before {
  content: open-quote;
}
.quote::after {
  content: close-quote;
}
```

#### Result

### Text as quotes and empty quotes

This example demonstrates using `<string>` values that aren't quotation marks. We create open quotes that indicate the speaker rather than adding quotation marks and, as there are no opening quotation marks, we'll create empty closing quotes.

#### HTML

```html
<ul>
  <li><q data-speaker="karen">Hello</q></li>
  <li><q data-speaker="chad">Hi</q></li>
  <li><q data-speaker="karen">this conversation is not interesting</q></li>
  <li>
    <q data-speaker="pat"
      >OMG! <q>Hi</q>? Seriously? at least <q>hello</q> is five letters long.</q
    >
  </li>
</ul>
```

#### CSS

For each `quotes` value, we set the opening "quote" to indicate the speaker and the closing quote to an empty string (because nothing needs closing visually), while nested quotes are set to `auto`. By using `auto`, the nested quotes will be surrounded by the nested quotation characters that are normal for the parent's inherited language. Because `quotes` is inherited, and we reset the nested `<q>` elements to `auto`, they use the language's own quotation marks instead of the speaker text set on the parent. As the speaker text is a first-level quotation, the nested `<q>` elements are second-level, rendered as nested quotes using the language's second-level quotation marks.

```css
[data-speaker="karen" i] {
  quotes: "She said: " "";
}
[data-speaker="chad" i] {
  quotes: "He said: " "";
}
[data-speaker="pat" i] {
  quotes: "They said: " "";
}
[data-speaker] q {
  quotes: auto;
}
```

```css
li {
  padding: 0.5em 0;
}
```

#### Result

### Nested quotes in a different language

This example compares `auto` and `match-parent` for quotations nested inside other quotations that are in a different language, both with and without customized quotes.

#### HTML

Each list item below contains an English paragraph that quotes Japanese text, which quotes German text, which quotes French text. The text of each quotation names its language, so you can see which quotation marks it gets.

The first two list items use the default quotation marks for the outer quotation. The last two have a `custom` class, which we'll use to set custom quotation marks.

```html
<ul>
  <li class="auto">
    <code>auto</code>:
    <p lang="en">
      English
      <q lang="ja"
        >日本語 <q lang="de">Deutsch <q lang="fr">français</q></q></q
      >
    </p>
  </li>
  <li class="match-parent">
    <code>match-parent</code>:
    <p lang="en">
      English
      <q lang="ja"
        >日本語 <q lang="de">Deutsch <q lang="fr">français</q></q></q
      >
    </p>
  </li>
  <li class="custom auto">
    <code>auto</code> with custom quotes:
    <p lang="en">
      English
      <q lang="ja"
        >日本語 <q lang="de">Deutsch <q lang="fr">français</q></q></q
      >
    </p>
  </li>
  <li class="custom match-parent">
    <code>match-parent</code> with custom quotes:
    <p lang="en">
      English
      <q lang="ja"
        >日本語 <q lang="de">Deutsch <q lang="fr">français</q></q></q
      >
    </p>
  </li>
</ul>
```

#### CSS

The `custom` class sets two levels of quotation marks, which the outer quotation inherits. The `auto` rule, in the first custom example, uses the `q q` selector, which only matches `<q>` elements nested inside other `<q>` elements and the outer quotation keeps the quotation marks it inherits. The second `custom` example uses the `match-parent` rule, which applies to all quotations, so the outer quotation gets its quotation marks from the paragraph, and nested quotations inherit that set.

```css
.custom {
  quotes: "$" "&" "#" "@";
}

.auto q q {
  quotes: auto;
}

.match-parent q {
  quotes: match-parent;
}
```

```css
li {
  padding: 0.5em 0;
}

p {
  margin: 0.25em 0 0;
}

@supports not (quotes: match-parent) {
  body::before {
    content: "Your browser doesn't support the 'match-parent' value of the 'quotes' property.";
    background-color: wheat;
    display: block;
    text-align: center;
    padding: 1rem 0;
  }
}
```

#### Result

With `auto`, each nested quotation gets quotation marks for its parent's language:

- The Japanese quotation is inside a paragraph with `lang="en"` (English), so it gets English quotation marks (`“` and `”`): `“日本語 …”`. With custom quotes, it instead uses the first pair of custom quotation marks (`$` and `&`), which it inherits from the list item: `$日本語 …&`.
- The German quotation is inside the Japanese quotation (`lang="ja"`), so it gets Japanese second-level quotation marks (`『` and `』`): `『Deutsch …』`. This is the same with custom quotes, because `auto` replaces the custom quotation marks.
- The French quotation is inside the German quotation (`lang="de"`), so it gets German second-level quotation marks (`‚` and `‘`): `‚français‘`. This is also the same with custom quotes.

With `match-parent`, the nested quotations use the same set as the outer quotation:

- The Japanese quotation is inside a paragraph with `lang="en"` (English), so it uses the English set. It's the outer quotation, so it gets the first pair (`“` and `”`): `“日本語 …”`. With custom quotes, the paragraph has the custom quotation marks (inherited from the list item), so the Japanese quotation uses that set and gets its first pair (`$` and `&`): `$日本語 …&`.
- The German and French quotations inherit the English set, even though their `lang` attributes are different, so they get English second-level quotation marks (`‘` and `’`): `‘Deutsch …’` and `‘français’`. With custom quotes, they inherit the custom set: the German quotation gets the second pair (`#` and `@`): `#Deutsch …@`, and the French quotation, which is nested more deeply than the number of pairs, reuses the last pair: `#français@`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/quotes. Licence: CC BY-SA 2.5, code examples CC0.
