# Understand an error

[Documentation](../README.md) · Tutorial

Paste the whole message. Fenvyr shows the lines of your project it points to, then the offline documentation, then the model's view, which is marked because it can be wrong.

```
/explain src/main.rs:17
/docs E0382
/docs strings.Split
/docs python for loop
```

Add your own notes or a framework's documentation, and they are searched too:

```
fenvyr docs --add C:\docs\react
```

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
