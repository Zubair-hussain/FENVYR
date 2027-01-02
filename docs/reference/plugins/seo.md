# /seo plugin

[Documentation](../README.md) · Plugins

Checks web pages for search engines: titles, descriptions, headings, sharing pictures.

## In the terminal app or the app window

```
/seo [path]
```

## From a terminal or a script

```
fenvyr seo [PATH]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

It needs no model and no internet.

## The 14 rules

### E001: The page has no title

Severity: high. Add &lt;title&gt; with the subject of this page, up to about 60 characters.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><title>Red fox facts</title></head></html>
```

### E002: The page has no description

Severity: medium. Add &lt;meta name=&quot;description&quot; content=&quot;...&quot;&gt; with one or two sentences that say what the page offers.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><meta name="description" content="Where foxes live"></head></html>
```

### E003: The page has no main heading

Severity: medium. Add one &lt;h1&gt; that says what the page is about.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html><body><h1>Foxes</h1></body></html>
```

### E004: The page does not name its own address

Severity: low. Add &lt;link rel=&quot;canonical&quot; href=&quot;https://...&quot;&gt;, so copies of the page count as one.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><link rel="canonical" href="https://example.com/"></head></html>
```

### E005: No title for shared links

Severity: low. Add &lt;meta property=&quot;og:title&quot; content=&quot;...&quot;&gt;.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><meta property="og:title" content="Foxes"></head></html>
```

### E006: No picture for shared links

Severity: low. Add &lt;meta property=&quot;og:image&quot; content=&quot;https://...&quot;&gt; with a picture of 1200 x 630 pixels.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><meta property="og:image" content="https://example.com/fox.png"></head></html>
```

### E007: The page is not set up for phones

Severity: medium. Add &lt;meta name=&quot;viewport&quot; content=&quot;width=device-width,initial-scale=1&quot;&gt;.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><meta name="viewport" content="width=device-width"></head></html>
```

### E008: No structured data

Severity: low. Describe the page in a &lt;script type=&quot;application/ld+json&quot;&gt; block, such as Article, Product or FAQPage.

Reported:

```
<html lang="en"><head></head></html>
```

Accepted:

```
<html lang="en"><head><script type="application/ld+json">{}</script></head></html>
```

### E009: The page asks search engines to leave it out

Severity: medium. Remove noindex if people should find this page.

Reported:

```
<meta name="robots" content="noindex">
```

Accepted:

```
<meta name="robots" content="index">
```

### E010: The title is long and will be cut off

Severity: low. Keep it to about 60 characters, with the important words first.

Reported:

```
<title>Everything about foxes Everything about foxes Everything about foxes Everything about foxes </title>
```

Accepted:

```
<title>Everything about foxes</title>
```

### E011: The description is long and will be cut off

Severity: low. Keep it to about 155 characters.

Reported:

```
<meta name="description" content="Foxes live in many places. Foxes live in many places. Foxes live in many places. Foxes live in many places. Foxes live in many places. Foxes live in many places. Foxes live in many places. ">
```

Accepted:

```
<meta name="description" content="Foxes live in many places.">
```

### E012: More than one main heading

Severity: low. Keep one &lt;h1&gt; and make the others &lt;h2&gt;.

Reported:

```
<h1>Foxes</h1><p>x</p><h1>Wolves</h1>
```

Accepted:

```
<h1>Foxes</h1><h2>Wolves</h2>
```

### E013: The link text does not say where it goes

Severity: low. Name the page it leads to, such as &quot;Read the fox guide&quot;.

Reported:

```
<a href="/fox">click here</a>
```

Accepted:

```
<a href="/fox">The fox guide</a>
```

### E014: The picture has no description

Severity: medium. Add alt=&quot;...&quot; that says what it shows, or alt=&quot;&quot; if it is only decoration.

Reported:

```
<img src="fox.png">
```

Accepted:

```
<img src="fox.png" alt="A red fox">
```

[Source of this plugin: plugins/seo](https://github.com/Zubair-hussain/FENVYR/tree/main/plugins/seo)
