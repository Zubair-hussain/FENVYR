"""FenvyrBench: small, real programming mistakes with a visible check and a hidden test.

Each task is (name, language, split, kind, code, visible, hidden, line).
  kind "check": the compiler or syntax checker must find it, then it is fixed.
  kind "test":  the code runs but is wrong; `visible` is a failing test the tool
                may see, `hidden` is a second test it never sees.
`practice` tasks were used while building Fenvyr. `heldout` tasks were not
looked at while tuning, and only their score is reported as a result.
"""

T = []


def add(name, lang, split, kind, line, code, visible, hidden):
    T.append(dict(name=name, lang=lang, split=split, kind=kind, line=line, code=code.strip("\n") + "\n", visible=visible.strip("\n"), hidden=hidden.strip("\n")))


# ------------------------------------------------------------------ practice
add("discount", "javascript", "practice", "test", 2, """
function applyDiscount(price, percent) {
  return price - price * percent;
}
module.exports = { applyDiscount };
""", "assert.strictEqual(m.applyDiscount(200, 10), 180);", "assert.strictEqual(m.applyDiscount(80, 25), 60); assert.strictEqual(m.applyDiscount(5, 0), 5);")
add("sum_bounds", "javascript", "practice", "test", 3, """
