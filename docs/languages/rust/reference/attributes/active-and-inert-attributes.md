# Attributes: Active and inert attributes

An attribute is either active or inert. During attribute processing, *active attributes* remove themselves from the form they are on while *inert attributes* stay on.

The [`cfg`] and [`cfg_attr`] attributes are active. [Attribute macros] are active. All other attributes are inert.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/attributes.html. Licence: MIT or Apache-2.0.
