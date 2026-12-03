# pgage

[![Crates.io](https://img.shields.io/crates/v/pgage)](https://crates.io/crates/pgage)
[![Documentation](https://docs.rs/pgage/badge.svg)][docs]

A crate offering support for the [AGE](https://age.apache.org) PostgreSQL extension in Rust.

---

At a high level, `pgage` provides types with the capability to be encoded in an AGE `cypher` query
parameter map or be decoded from the AGE `agtype` containing a `cypher` query result, both being
compatible for use with the [`sqlx`][sqlx] query interface.

More information and example usage can be found in the crate [documentation][docs].

[docs]: https://docs.rs/pgage
[sqlx]: https://docs.rs/sqlx
