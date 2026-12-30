# readability-suspicious-call-argument: Options

**`MinimumIdentifierNameLength`**

Sets the minimum required length the argument and parameter names
need to have. Names shorter than this length will be ignored.
Default is `3`.

**`Abbreviations`**

For the **Abbreviation** heuristic
(`see here`), this option configures the
abbreviations in the `"abbreviation=abbreviated_value"` format.
The option is a string, with each value joined by `";"`.

By default, the following abbreviations are set:

- `addr=address`
- `arr=array`
- `attr=attribute`
- `buf=buffer`
- `cl=client`
- `cnt=count`
- `col=column`
- `cpy=copy`
- `dest=destination`
- `dist=distance`
- `dst=distance`
- `elem=element`
- `hght=height`
- `i=index`
- `idx=index`
- `len=length`
- `ln=line`
- `lst=list`
- `nr=number`
- `num=number`
- `pos=position`
- `ptr=pointer`
- `ref=reference`
- `src=source`
- `srv=server`
- `stmt=statement`
- `str=string`
- `val=value`
- `var=variable`
- `vec=vector`
- `wdth=width`

The configuration options for each implemented heuristic (see above) is
constructed dynamically.
In the following, `<HeuristicName>` refers to one of the keys from the
heuristics implemented.

**`<HeuristicName>`**

`true` or `false`, whether a particular heuristic, such as `Equality` or
`Levenshtein` is enabled.

Default is `true` for every heuristic.

**`<HeuristicName>DissimilarBelow, <HeuristicName>SimilarAbove`**

A value between `0` and `100`, expressing a percentage.
The bounds set what percentage of similarity the heuristic must deduce
for the two identifiers to be considered similar or dissimilar by the
check.

Given arguments `arg1` and `arg2` passed to `param1` and `param2`,
respectively, the bounds check is performed in the following way:
If the similarity of the currently passed argument order
(`arg1` to `param1`) is **below** the
{option}`<HeuristicName>DissimilarBelow` threshold, and
the similarity of the suggested swapped order (`arg1` to `param2`) is
**above** the {option}`<HeuristicName>SimilarAbove` threshold, the swap is reported.

For the defaults of each heuristic, `see above`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/suspicious-call-argument.html. Licence: Apache-2.0 with LLVM exceptions.
