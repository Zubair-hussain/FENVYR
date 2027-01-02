# /access plugin

[Documentation](../README.md) · Plugins

Checks that everyone can use your pages: screen readers, keyboard, zoom.

## In the terminal app or the app window

```
/access [path]
```

## From a terminal or a script

```
fenvyr access [PATH]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

It needs no model and no internet.

## The 10 rules

### W001: The picture has no text for screen readers

Severity: high. Add alt=&quot;...&quot; that says what it shows, or alt=&quot;&quot; if it is only decoration.

Reported:

```
<img src="fox.png">
```

Accepted:

```
<img src="fox.png" alt="A red fox">
```

### W002: The page does not say its language

Severity: medium. Write &lt;html lang=&quot;en&quot;&gt;, with your own language.

Reported:

```
<html><body></body></html>
```

Accepted:

```
<html lang="en"><body></body></html>
```

### W003: People cannot zoom in

Severity: high. Remove user-scalable=no and maximum-scale from the viewport.

Reported:

```
<meta name="viewport" content="width=device-width,user-scalable=no">
```

Accepted:

```
<meta name="viewport" content="width=device-width,initial-scale=1">
```

### W004: The button or link has no name

Severity: high. Put text in it, or add aria-label=&quot;...&quot;.

Reported:

```
<button class="x"></button>
```

Accepted:

```
<button aria-label="Close"></button>
```

### W005: A tabindex above 0 changes the order of the keyboard

Severity: low. Use tabindex=&quot;0&quot; and put the elements in the right order.

Reported:

```
<div tabindex="3">a</div>
```

Accepted:

```
<div tabindex="0">a</div>
```

### W006: Check that this field has a label

Severity: low. Connect a &lt;label for=&quot;...&quot;&gt; to its id, or add aria-label. A placeholder is not a label.

Reported:

```
<input type="email" placeholder="Email">
```

Accepted:

```
<input type="email" id="email">
```

### W007: The video starts by itself with sound

Severity: medium. Add muted, or let people start it.

Reported:

```
<video src="a.mp4" autoplay></video>
```

Accepted:

```
<video src="a.mp4" autoplay muted></video>
```

### W008: This can be clicked, but not reached with the keyboard

Severity: medium. Use a &lt;button&gt;.

Reported:

```
<div onclick="go()">Go</div>
```

Accepted:

```
<button onclick="go()">Go</button>
```

### W009: The mark that shows where the keyboard is was removed

Severity: low. Keep an outline, or style :focus-visible.

Reported:

```
a:focus { outline: none }
```

Accepted:

```
a:focus { outline: 2px solid }
```

### W010: The frame has no title

Severity: medium. Add title=&quot;...&quot; that says what is inside.

Reported:

```
<iframe src="map.html"></iframe>
```

Accepted:

```
<iframe src="map.html" title="Map"></iframe>
```

[Source of this plugin: plugins/access](https://github.com/Zubair-hussain/FENVYR/tree/main/plugins/access)
