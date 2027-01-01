# Audit with /sightaud

[Documentation](../README.md) · Tutorial

sightaud is a plugin that comes with Fenvyr.

```
/sightaud
/sightaud src/api
```

From a script, with a report or for GitHub code scanning:

```
fenvyr sightaud --format md > audit.md
fenvyr sightaud --format sarif > audit.sarif
fenvyr sightaud --fail-on high
```

To silence one finding, add a comment with the rule's name on the same line or the line above: `// sightaud:ignore J001`.

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
