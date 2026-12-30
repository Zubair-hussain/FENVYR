# readability-suspicious-call-argument: Heuristics

The following heuristics are implemented in the check.
If **any** of the enabled heuristics deem the arguments to be provided out of
order, a warning will be issued.

The heuristics themselves are implemented by considering pairs of strings, and
are symmetric, so in the following there is no distinction on which string is
the argument name and which string is the parameter name.

### Equality

The most trivial heuristic, which compares the two strings for case-insensitive
equality.

### Abbreviation

Common abbreviations can be specified which will deem the strings similar if
the abbreviated and the abbreviation stand together.
For example, if `src` is registered as an abbreviation for `source`, then
the following code example will be warned about.

```c++
void foo(int source, int x);

foo(b, src);
```

The abbreviations to recognise can be configured with the
`Abbreviations`.
This heuristic is case-insensitive.

### Prefix

The *prefix* heuristic reports if one of the strings is a sufficiently long
prefix of the other string, e.g. `target` to `targetPtr`.
The similarity percentage is the length ratio of the prefix to the longer
string, in the previous example, it would be `6 / 9 = 66.66...`%.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `25`% dissimilar and above `30`% similar.
This heuristic is case-insensitive.

### Suffix

Analogous to the `Prefix` heuristic.
In the case of `oldValue` and `value` compared, the similarity percentage
is `5 / 8 = 62.5`%.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `25`% dissimilar and above `30`% similar.
This heuristic is case-insensitive.

### Substring

The substring heuristic combines the prefix and the suffix heuristic, and tries
to find the *longest common substring* in the two strings provided.
The similarity percentage is the ratio of the found longest common substring
against the *longer* of the two input strings.
For example, given `val` and `rvalue`, the similarity is `3 / 6 = 50`%.
If no characters are common in the two string, `0`%.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `40`% dissimilar and above `50`% similar.
This heuristic is case-insensitive.

### Levenshtein distance (as `Levenshtein`)

The [Levenshtein distance](http://en.wikipedia.org/wiki/Levenshtein_distance)
describes how many single-character changes (additions, changes, or removals)
must be applied to transform one string into another.

The Levenshtein distance is translated into a similarity percentage by dividing
it with the length of the *longer* string, and taking its complement with
regards to `100`%.
For example, given `something` and `anything`, the distance is `4` edits,
and the similarity percentage is `100`% `- 4 / 9 = 55.55...`%.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `50`% dissimilar and above `66`% similar.
This heuristic is case-sensitive.

### Jaro--Winkler distance (as `JaroWinkler`)

The [Jaro--Winkler distance](http://en.wikipedia.org/wiki/Jaro–Winkler_distance)
is an edit distance like the Levenshtein distance.
It is calculated from the amount of common characters that are sufficiently
close to each other in position, and to-be-changed characters.
The original definition of Jaro has been extended by Winkler to weigh prefix
similarities more.
The similarity percentage is expressed as an average of the common and
non-common characters against the length of both strings.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `75`% dissimilar and above `85`% similar.
This heuristic is case-insensitive.

### Sørensen--Dice coefficient (as `Dice`)

The [Sørensen--Dice coefficient](http://en.wikipedia.org/wiki/Sørensen–Dice_coefficient)
was originally defined to measure the similarity of two sets.
Formally, the coefficient is calculated by dividing `2 * #(intersection)` with
`#(set1) + #(set2)`, where `#()` is the cardinality function of sets.
This metric is applied to strings by creating bigrams (substring sequences of
length 2) of the two strings and using the set of bigrams for the two strings
as the two sets.

This heuristic can be configured with {option}`<HeuristicName>DissimilarBelow` and
{option}`<HeuristicName>SimilarAbove`.
The default bounds are: below `60`% dissimilar and above `70`% similar.
This heuristic is case-insensitive.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/suspicious-call-argument.html. Licence: Apache-2.0 with LLVM exceptions.
