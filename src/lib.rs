//! # `pgage`
//!
//! Query PostgreSQL with the [AGE](https://age.apache.org) extension in Rust.
//!
//! ## AGE and `agtype`
//!
//! AGE adds graph storage and openCypher queries to PostgreSQL. Cypher runs
//! inside SQL through the function `cypher(graph, query[,params])`, which
//! returns a set. Every column it returns has a single SQL type, `agtype`,
//! so the SQL caller must declare one `agtype` column for each value the Cypher
//! `RETURN` produces:
//!
//! ```sql
//! SELECT * FROM cypher('social', $$
//!     MATCH (p:Person)-[k:KNOWS]->(q:Person) RETURN p, k, q.name
//! $$) AS (p agtype, k agtype, name agtype);
//! ```
//!
//! An `agtype` is a superset of JSON. It keeps integers and floats apart, and
//! it can hold graph entities. Their text form is a JSON object followed by a
//! type annotation:
//!
//! ```text
//! {"id": 844424930131969, "label": "Person", "properties": {"name": "A"}}::vertex
//! ```
//!
//! AGE must be loaded on each connection before any of this works:
//! `LOAD 'age'; SET search_path = ag_catalog, "$user", public;`.
//!
//! ## [`AgType`]
//!
//! [`AgType<T>`] is a newtype for an `agtype` column, and it provides the
//! translation of an `agtype` for suitable `T`.  `T` can be:
//!
//! - a scalar: integers, floats, `bool` or `String`;
//! - a list, `Vec<T>` (for example from Cypher's `collect(...)`);
//! - a map, [`cypher::Map`];
//! - a graph value: [`cypher::Vertex<E>`], [`cypher::Edge<E>`] or
//!   [`cypher::Path<V, E>`].
//!
//! The `E` in a graph value is an entity's *properties*: a type that
//! derives [`Entity`] (plus `Serialize`/`Deserialize`). By default the label
//! is the type's name, and `#[pgage(label = "...")]` overrides it. To accept
//! several labels in one column, derive `Entity` on an enum.
//!
//! A SQL `NULL` decodes as `Option<AgType<T>>`.
//!
//! ## Usage with sqlx
//!
//! `AgType` implements the required `sqlx` API to bind query results and it
//! provides the encoding of user-defined types into an `agtype` parameter map.
//!
//! ```rust,no_run
//! # async fn f() -> Result<(), sqlx::Error> {
//! use pgage::cypher::Vertex;
//! use pgage::{AgType, Entity};
//! use serde::{Deserialize, Serialize};
//! use sqlx::Executor;
//! use sqlx::postgres::PgPoolOptions;
//!
//! #[derive(Debug, Deserialize, Entity, PartialEq, Serialize)]
//! struct Person {
//!     name: String,
//!     age: Option<i64>,
//! }
//!
//! // Loads AGE on every pooled connection:
//! let pool = pgage::pool_options()
//!     .connect("postgresql://postgres:postgres@localhost:5432")
//!     .await?;
//!
//! // An `Entity` binds as an `agtype` parameter map. Cypher reads its
//! // fields as `$name`, `$age`, ...
//! let a = Person { name: "A".into(), age: Some(29) };
//! let (v,): (AgType<Vertex<Person>>,) = sqlx::query_as(
//!     "SELECT * FROM cypher('social', $$
//!         CREATE (p:Person {name: $name, age: $age}) RETURN p
//!     $$, $1) AS (p agtype)",
//! )
//! .bind(&a)
//! .fetch_one(&pool)
//! .await?;
//!
//! assert_eq!(v.label(), "Person");
//! assert_eq!(v.properties(), &a);
//! # Ok(())
//! # }
//! ```
use sqlx::Executor as _;
use sqlx::postgres::PgPoolOptions;

// Version byte that starts the binary format of an `agtype`.
#[doc(hidden)]
pub const AGTYPE_VERSION: u8 = 1;

mod agtype;
pub use agtype::AgType;

pub mod cypher;

extern crate pgage_derive;
pub use pgage_derive::Entity;

/// Errors that can occur in the course of an operation.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct AgError(#[from] pub(crate) AgErrorImpl);

impl AgError {
    /// New error value.
    pub fn new<T: std::fmt::Display>(msg: T) -> Self {
        <Self as serde::de::Error>::custom(msg)
    }
}

impl serde::de::Error for AgError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        AgErrorImpl::Custom(msg.to_string()).into()
    }

    fn unknown_variant(
        variant: &str,
        expected: &'static [&'static str],
    ) -> Self {
        AgErrorImpl::UnknownLabel { found: variant.into(), expected }.into()
    }
}

/// Connection pool options that load AGE on every new connection.
///
/// Configure the pool as usual and connect.  Calling [`after_connect`] on this
/// value will replace the correct hook.  If you are in need of your own custom
/// hook logic, you must load the extension yourself.
///
/// ```rust
/// # async fn f() -> Result<(), sqlx::Error> {
/// use sqlx::{Executor as _, PgPool};
/// use sqlx::postgres::PgPoolOptions;
///
/// let pool = pgage::pool_options()
///     .max_connections(5)
///     .acquire_timeout(std::time::Duration::from_secs(60))
///     .connect("postgresql://postgres:postgres@localhost:5432")
///     .await?;
///
/// // Custom `after_connect` hook that sets `application_name`:
/// let opts = PgPoolOptions::new().after_connect(|c, _| {
///     Box::pin(async move {
///         c.execute(
///             r#"LOAD 'age'; SET application_name = 'eg'; SET search_path = ag_catalog, "$user", public"#
///         )
///         .await?;
///         Ok(())
///     })
/// });
/// #     Ok(())
/// # }
/// ```
///
pub fn pool_options() -> PgPoolOptions {
    PgPoolOptions::new().after_connect(|c, _| {
        Box::pin(async move {
            c.execute(
                r#"LOAD 'age'; SET search_path = ag_catalog, "$user", public"#,
            )
            .await?;
            Ok(())
        })
    })
}

#[derive(Debug, thiserror::Error)]
enum AgErrorImpl {
    #[error("uknonwn label `{found}`, expected one of {expected:?}")]
    UnknownLabel { found: String, expected: &'static [&'static str] },
    #[error("{0}")]
    Custom(String),
}

// Proc macro module paths
#[doc(hidden)]
pub mod private {
    pub extern crate serde;
    pub extern crate serde_json;
    pub extern crate sqlx;
    pub use super::AGTYPE_VERSION;
}
