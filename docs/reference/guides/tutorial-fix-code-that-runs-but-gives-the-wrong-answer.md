# Fix code that runs but gives the wrong answer

[Documentation](../README.md) · Tutorial

No compiler can see this kind of mistake, but a test can:

```
/fix run node price.test.js
/fix run go test ./...
/fix run python test_calc.py
```

Fenvyr runs the command, follows the failure to the code that caused it, and repairs it until the command passes. If fixing one bug uncovers the next, it carries on. If the command never passes, every change is taken back.

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
