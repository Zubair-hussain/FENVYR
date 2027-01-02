# cloud in engine/src/model.rs

[Documentation](../README.md) · Source reference

A model on Fenvyr&#x27;s service. Nothing is sent until the first question.

## Signature

```
pub fn cloud(name: &str) -> Result<Model>
```

## Source

```
    pub fn cloud(name: &str) -> Result<Model> {
        let (name, _) = cloud::MODELS.iter().find(|m| m.0 == name).with_context(|| format!("there is no cloud model {name}. Choose from {}", cloud::MODELS.map(|m| m.0).join(", ")))?;
        Ok(Model { name: name.to_string(), at: At::Cloud(cloud::account().context("the cloud models need a key. Connect with: cloud connect ADDRESS KEY")?) })
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/model.rs, lines 54 to 57](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L54-L57)

## See also

- [engine/src/model.rs](../source/engine-model.md)
