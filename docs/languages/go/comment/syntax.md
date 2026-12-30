# Go Doc Comments: Syntax

Go doc comments are written in a simple syntax that supports
paragraphs, headings, links, lists, and preformatted code blocks.
To keep comments lightweight and readable in source files,
there is no support for complex features like font changes or raw HTML.
Markdown aficionados can view the syntax as a simplified subset of Markdown.

The standard formatter [gofmt](/cmd/gofmt) reformats doc comments
to use a canonical formatting for each of these features.
Gofmt aims for readability and user control over how comments
are written in source code but will adjust presentation to make
the semantic meaning of a particular comment clearer,
analogous to reformatting `1+2 * 3` to `1 + 2*3` in ordinary source code.

Gofmt removes leading and trailing blank lines in doc comments.
If all lines in a doc comment begin with the same sequence of
spaces and tabs, gofmt removes that prefix.

### Paragraphs

A paragraph is a span of unindented non-blank lines.
We've already seen many examples of paragraphs.

A pair of consecutive backticks (\` U+0060)
is interpreted as a Unicode left quote (“ U+201C),
and a pair of consecutive single quotes (\' U+0027)
is interpreted as a Unicode right quote (” U+201D).

Gofmt preserves line breaks in paragraph text: it does not rewrap the text.
This allows the use of [semantic linefeeds](https://rhodesmill.org/brandon/2012/one-sentence-per-line/),
as seen earlier.
Gofmt replaces duplicated blank lines between paragraphs
with a single blank line.
Gofmt also reformats consecutive backticks or single quotes
to their Unicode interpretations.

#### Notes

Notes are special comments of the form `MARKER(uid): body`.
MARKER should consist of 2 or more upper case `[A-Z]` letters,
identifying the type of note, while uid is at least 1 character,
usually a username of someone who can provide more information.
The `:` following the uid is optional.

Notes are collected and rendered in their own section on pkg.go.dev.

For example:

	// TODO(user1): refactor to use standard library context
	// BUG(user2): not cleaned up
	var ctx context.Context

#### Deprecations

Paragraphs starting with `Deprecated: ` are treated as deprecation notices.
Some tools will warn when deprecated identifiers are used.
[pkg.go.dev](https://pkg.go.dev) will hide their docs by default.

Deprecation notices are followed by some information about the deprecation,
and a recommendation on what to use instead, if applicable.
The paragraph does not have to be the last paragraph in the doc comment.

For example:

	// Package rc4 implements the RC4 stream cipher.
	//
	// Deprecated: RC4 is cryptographically broken and should not be used
	// except for compatibility with legacy systems.
	//
	// This package is frozen and no new functionality will be added.
	package rc4

	// Reset zeros the key data and makes the Cipher unusable.
	//
	// Deprecated: Reset can't guarantee that the key will be entirely removed from
	// the process's memory.
	func (c *Cipher) Reset()

### Headings

A heading is a line beginning with a number sign (U+0023) and then a space and the heading text.
To be recognized as a heading, the line must be unindented and set off from adjacent paragraph text
by blank lines.

For example:

	// Package strconv implements conversions to and from string representations
	// of basic data types.
	//
	// # Numeric Conversions
	//
	// The most common numeric conversions are [Atoi] (string to int) and [Itoa] (int to string).
	...
	package strconv

On the other hand:

	// #This is not a heading, because there is no space.
	//
	// # This is not a heading,
	// # because it is multiple lines.
	//
	// # This is not a heading,
	// because it is also multiple lines.
	//
	// The next paragraph is not a heading, because there is no additional text:
	//
	// #
	//
	// In the middle of a span of non-blank lines,
	// # this is not a heading either.
	//
	//     # This is not a heading, because it is indented.

The # syntax was added in Go 1.19.
Before Go 1.19, headings were identified implicitly by single-line paragraphs
satisfying certain conditions, most notably the lack of any terminating punctuation.

Gofmt reformats [lines treated as implicit headings](https://github.com/golang/proposal/blob/master/design/51082-godocfmt.md#headings)
by earlier versions of Go to use # headings instead.
If the reformatting is not appropriate—that is, if the line was not meant to be a heading—the easiest
way to make it a paragraph is to introduce terminating punctuation
such as a period or colon, or to break it into two lines.

### Links

A span of unindented non-blank lines defines link targets
when every line is of the form “[Text]: URL”.
In other text in the same doc comment,
“[Text]” represents a link to URL using the given text—in HTML,
\Text\.
For example:

	// Package json implements encoding and decoding of JSON as defined in
	// [RFC 7159]. The mapping between JSON and Go values is described
	// in the documentation for the Marshal and Unmarshal functions.
	//
	// For an introduction to this package, see the article
	// “[JSON and Go].”
	//
	// [RFC 7159]: https://tools.ietf.org/html/rfc7159
	// [JSON and Go]: https://golang.org/doc/articles/json_and_go.html
	package json

By keeping URLs in a separate section,
this format only minimally interrupts the flow of the actual text.
It also roughly matches the Markdown
[shortcut reference link format](https://spec.commonmark.org/0.30/#shortcut-reference-link),
without the optional title text:
a link starts at the right-most (innermost) "[" and ends with the first "]" following it.
For example, in "... [Text [Link] ...", "[Link]" represents the link, not "[Text [Link]".

If there is no corresponding URL declaration,
then (except for doc links, described in the next section)
“[Text]” is not a hyperlink, and the square brackets are preserved
when displayed.
Each doc comment is considered independently:
link target definitions in one comment do not affect other comments.

Although link target definition blocks may be interleaved with
ordinary paragraphs, gofmt moves all link target definitions to
the end of the doc comment,
in up to two blocks: first a block containing all the link targets
that are referenced in the comment, and then a block
containing all the targets _not_ referenced in the comment.
The separate block makes unused targets easy
to notice and fix (in case the links or the definitions have typos)
or to delete (in case the definitions are no longer needed).

Plain text that is recognized as a URL is automatically linked in HTML renderings.

### Doc links

Doc links are links of the form “[Name1]” or “[Name1.Name2]” to refer
to exported identifiers in the current package, or “[pkg]”,
“[pkg.Name1]”, or “[pkg.Name1.Name2]” to refer to identifiers in other
packages.

For example:

	package bytes

	// ReadFrom reads data from r until EOF and appends it to the buffer, growing
	// the buffer as needed. The return value n is the number of bytes read. Any
	// error except [io.EOF] encountered during the read is also returned. If the
	// buffer becomes too large, ReadFrom will panic with [ErrTooLarge].
	func (b *Buffer) ReadFrom(r io.Reader) (n int64, err error) {
		...
	}

The bracketed text for a symbol link
can include an optional leading star, making it easy to refer to
pointer types, such as \[\*bytes.Buffer\].

When referring to other packages, “pkg” can be either a full import path
or the assumed package name of an existing import. The assumed package
name is either the identifier in a renamed import or else
[the name assumed by
goimports](https://pkg.go.dev/golang.org/x/tools/internal/imports#ImportPathToAssumedName).
(Goimports inserts renamings when that assumption is not correct, so
this rule should work for essentially all Go code.)
For example, if the current package imports encoding/json,
then “[json.Decoder]” can be written in place of “[encoding/json.Decoder]”
to link to the docs for encoding/json's Decoder.
If different source files in a package import different packages using the same name,
then the shorthand is ambiguous and cannot be used.

A “pkg” is only
assumed to be a full import path if it starts with a domain name (a
path element with a dot) or is one of the packages from the standard
library (“[os]”, “[encoding/json]”, and so on).
For example, `[os.File]` and `[example.com/sys.File]` are documentation links
(the latter will be a broken link),
but `[os/sys.File]` is not, because there is no os/sys package in the standard library.

To avoid problems with
maps, generics, and array types, doc links must be both preceded and
followed by punctuation, spaces, tabs, or the start or end of a line.
For example, the text “map[ast.Expr]TypeAndValue” does not contain
a doc link.

### Lists

A list is a span of indented or blank lines
(which would otherwise be a code block,
as described in the next section)
in which the first indented line begins with
a bullet list marker or a numbered list marker.

A bullet list marker is a star, plus, dash, or Unicode bullet
(*, +, -, •; U+002A, U+002B, U+002D, U+2022)
followed by a space or tab and then text.
In a bullet list, each line beginning with a bullet list
marker starts a new list item.

For example:

	package url

	// PublicSuffixList provides the public suffix of a domain. For example:
	//   - the public suffix of "example.com" is "com",
	//   - the public suffix of "foo1.foo2.foo3.co.uk" is "co.uk", and
	//   - the public suffix of "bar.pvt.k12.ma.us" is "pvt.k12.ma.us".
	//
	// Implementations of PublicSuffixList must be safe for concurrent use by
	// multiple goroutines.
	//
	// An implementation that always returns "" is valid and may be useful for
	// testing but it is not secure: it means that the HTTP server for foo.com can
	// set a cookie for bar.com.
	//
	// A public suffix list implementation is in the package
	// golang.org/x/net/publicsuffix.
	type PublicSuffixList interface {
		...
	}

A numbered list marker is a decimal number of any length
followed by a period or right parenthesis, then a space or tab, and then text.
In a numbered list, each line beginning with a number list marker starts a new list item.
Item numbers are left as is, never renumbered.

For example:

	package path

	// Clean returns the shortest path name equivalent to path
	// by purely lexical processing. It applies the following rules
	// iteratively until no further processing can be done:
	//
	//  1. Replace multiple slashes with a single slash.
	//  2. Eliminate each . path name element (the current directory).
	//  3. Eliminate each inner .. path name element (the parent directory)
	//     along with the non-.. element that precedes it.
	//  4. Eliminate .. elements that begin a rooted path:
	//     that is, replace "/.." by "/" at the beginning of a path.
	//
	// The returned path ends in a slash only if it is the root "/".
	//
	// If the result of this process is an empty string, Clean
	// returns the string ".".
	//
	// See also Rob Pike, “[Lexical File Names in Plan 9].”
	//
	// [Lexical File Names in Plan 9]: https://9p.io/sys/doc/lexnames.html
	func Clean(path string) string {
		...
	}

List items only contain paragraphs, not code blocks or nested lists.
This avoids any space-counting subtlety as well as questions about
how many spaces a tab counts for in inconsistent indentation.

Gofmt reformats bullet lists to use a dash as the bullet marker,
two spaces of indentation before the dash,
and four spaces of indentation for continuation lines.

Gofmt reformats numbered lists to use a single space before the number,
a period after the number, and again
four spaces of indentation for continuation lines.

Gofmt preserves but does not require a blank line between a list and the preceding paragraph.
It inserts a blank line between a list and the following paragraph or heading.

### Code blocks

A code block is a span of indented or blank lines
not starting with a bullet list marker or numbered list marker.
It is rendered as preformatted text (a \ block in HTML).

Code blocks often contain Go code. For example:

{{raw `
	package sort

	// Search uses binary search...
	//
	// As a more whimsical example, this program guesses your number:
	//
	//	func GuessingGame() {
	//		var s string
	//		fmt.Printf("Pick an integer from 0 to 100.\n")
	//		answer := sort.Search(100, func(i int) bool {
	//			fmt.Printf("Is your number <= %d? ", i)
	//			fmt.Scanf("%s", &s)
	//			return s != "" && s[0] == 'y'
	//		})
	//		fmt.Printf("Your number is %d.\n", answer)
	//	}
	func Search(n int, f func(int) bool) int {
		...
	}
`}}

Of course, code blocks also often contain preformatted text besides code. For example:

{{raw `
	package path

	// Match reports whether name matches the shell pattern.
	// The pattern syntax is:
	//
	//	pattern:
	//		{ term }
	//	term:
	//		'*'         matches any sequence of non-/ characters
	//		'?'         matches any single non-/ character
	//		'[' [ '^' ] { character-range } ']'
	//		            character class (must be non-empty)
	//		c           matches character c (c != '*', '?', '\\', '[')
	//		'\\' c      matches character c
	//
	//	character-range:
	//		c           matches character c (c != '\\', '-', ']')
	//		'\\' c      matches character c
	//		lo '-' hi   matches character c for lo <= c <= hi
	//
	// Match requires pattern to match all of name, not just a substring.
	// The only possible returned error is [ErrBadPattern], when pattern
	// is malformed.
	func Match(pattern, name string) (matched bool, err error) {
		...
	}
`}}

Gofmt indents all lines in a code block by a single tab,
replacing any other indentation the non-blank lines have in common.
Gofmt also inserts a blank line before and after each code block,
distinguishing the code block clearly from the surrounding paragraph text.

### Directives

Directive comments such as `//go:generate` are not
considered part of a doc comment and are omitted from
rendered documentation.
Gofmt moves directive comments to the end of the doc comment,
preceded by a blank line.
For example:

	package regexp

	// An Op is a single regular expression operator.
	//
	//go:generate stringer -type Op -trimprefix Op
	type Op uint8

A directive comment is a line starting with the regular expression
`//(line |extern |export |[a-z0-9]+:[a-z0-9])`.

Tools may define their own directive comments using the form
`//toolname:directive arguments`.
Tool directives match the regular expression
`//([a-z0-9]+):([a-z0-9]\PZ*)($|\pZ+)(.*)`, where the first group
is the tool name and the second group is the directive name.
Optional arguments are separated from the directive name by
one or more Unicode whitespace characters.
Each tool may define its own argument syntax, but a common convention is a
sequence of space-separated arguments, where an argument may be
a bare word, or a double-quoted or backtick-quoted Go string.
The tool name `go` is reserved for use by the Go toolchain.

The [`go/ast.ParseDirective`](/pkg/go/ast#ParseDirective) function and its
related types parse the tool directive syntax.

---
Source: The Go project, https://go.dev/doc/comment. Licence: BSD 3-Clause, text CC BY 4.0.
