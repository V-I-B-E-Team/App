# Database schema: how it works and how to add a collection

## How it works

MongoDB has **collections** (like tables) and **documents** (like rows). On its own, it doesn't enforce any structure. To get table-like guarantees, `schema.rs` describes each collection with:

- **a name**,
- **a validator** (`$jsonSchema`): the "columns", their types, and which fields are required. MongoDB rejects inserts and updates that don't match it,
- **indexes**: unique constraints and faster lookups. `_id` always gets a unique index automatically, so it behaves like a primary key.

On every start, the backend calls `db::prepare()` (`mod.rs`), which:

1. waits until MongoDB is reachable (`connect`),
2. goes through `schema::collections()` (`schema.rs`):
   - a **missing collection** is created with its validator. On Tour de Cloud this happens on every deployment, because the database always starts empty,
   - an **existing collection** gets its validator updated to match the code (`collMod`),
   - **missing indexes** are created, and existing ones are left alone,
3. upserts the data that must always exist (`seed.rs`).

Every step is idempotent: it is safe on an empty database and on one that already has data.
**To change the database, you only edit the code.** There are no SQL scripts or migration files to run.

## Type mapping

The Rust types decide which BSON type gets stored (via serde), so they **must match** the validator:

| SQL idea  | `bsonType`           | Rust type                 |
| --------- | -------------------- | ------------------------- |
| BIGINT    | `long`               | `i64`                     |
| INT       | `int`                | `i32`                     |
| DOUBLE    | `double`             | `f64`                     |
| VARCHAR   | `string`             | `String`                  |
| BOOLEAN   | `bool`               | `bool`                    |
| TIMESTAMP | `date`               | `mongodb::bson::DateTime` |
| nullable  | `["string", "null"]` | `Option<String>`          |
| array     | `array`              | `Vec<T>`                  |
| ObjectId  | `objectId`           | `bson::oid::ObjectId`     |

## Indexes: what the `indexes` field is for

An index is a sorted lookup structure on one or more fields, like the index at the back of a book. It is MongoDB's equivalent of SQL's `CREATE INDEX` / `UNIQUE`. In `CollectionSpec`, the `indexes` field lists the indexes the collection should have, and `schema::apply()` creates any that are missing on every start.

Indexes are used for two things:

1. **Speed.** Without an index, a query like `find_one({ "name": "Central Station" })` has to scan every document in the collection. With an index on `name`, MongoDB jumps straight to the match. Index the fields you often **filter** (`find`), **sort** (`sort`) or **look up** by.
2. **Constraints.** A `unique` index makes MongoDB reject a second document with the same value, like SQL `UNIQUE`. This is the only way to enforce uniqueness in MongoDB, because the validator checks each document on its own and can't compare it with other documents.

You don't need an index on `_id`: MongoDB always creates a unique one automatically. That's why `_id` works as the primary key. If a collection needs no other indexes, use `indexes: vec![]`.

### Common kinds

```rust
// Unique index on one field: no two stops with the same name.
IndexModel::builder()
    .keys(doc! { "name": 1 })
    .options(IndexOptions::builder().name("stops_name_unique".to_owned()).unique(true).build())
    .build(),

// Ordinary (non-unique) index: only for speed, e.g. "all active stops".
IndexModel::builder()
    .keys(doc! { "active": 1 })
    .options(IndexOptions::builder().name("stops_active".to_owned()).build())
    .build(),

// Compound index: filter by `active` AND sort by `created_at` (newest first).
// 1 = ascending, -1 = descending. Field order matters: it also serves queries that
// filter on `active` alone, but not queries that filter on `created_at` alone.
IndexModel::builder()
    .keys(doc! { "active": 1, "created_at": -1 })
    .options(IndexOptions::builder().name("stops_active_created".to_owned()).build())
    .build(),

// Unique over a combination of fields (like SQL UNIQUE(a, b)).
IndexModel::builder()
    .keys(doc! { "line_id": 1, "stop_id": 1 })
    .options(IndexOptions::builder().name("line_stops_unique".to_owned()).unique(true).build())
    .build(),
```

Always set a `name`. It shows up in error messages (for example, `E11000 duplicate key error ... index: stops_name_unique`), and it makes the index easy to find with `db.stops.getIndexes()` in the Mongo shell.

### Handling a duplicate in code

Inserting a second stop with an existing name fails with a duplicate-key error (code `11000`). You can turn it into a `409 Conflict` in a handler:

```rust
use mongodb::error::{ErrorKind, WriteFailure};

match db.collection::<Stop>(STOPS).insert_one(&stop).await {
    Ok(_) => { /* 201 Created */ }
    Err(e) if matches!(*e.kind, ErrorKind::Write(WriteFailure::WriteError(ref w)) if w.code == 11000) => {
        /* 409 Conflict: a stop with this name already exists */
    }
    Err(e) => { /* 500 */ }
}
```

### Don't over-index

Every index speeds up reads but slows down writes a little and uses memory. Add an index when a query needs it, not for every field.

### Changing an index

`createIndexes` skips an index only if one with the **same name and the same definition** already exists. If you change the keys or options of an existing index (for example, make it `unique`) but keep the name, the backend fails on start with an `IndexOptionsConflict` / `IndexKeySpecsConflict` error.

- **In production** this can't happen, because every deployment starts with an empty database.
- **Locally**, run `docker compose down -v`, or give the changed index a new name. Removing an index from the list doesn't drop it from an existing database either.

## Example: a `stops` collection with a BIGINT primary key

### 1. Describe it in `schema.rs`

Add the collection names next to `TEAMS`:

```rust
pub const STOPS: &str = "stops";
pub const COUNTERS: &str = "counters"; // auto-increment ids, see step 3
```

Then add entries to the `vec![...]` in `collections()`:

```rust
CollectionSpec {
    name: STOPS,
    validator: doc! {
        "$jsonSchema": {
            "bsonType": "object",
            "required": ["_id", "name", "latitude", "longitude", "capacity", "active", "created_at"],
            "additionalProperties": false, // reject fields not listed below
            "properties": {
                "_id":         { "bsonType": "long" },                  // BIGINT primary key
                "name":        { "bsonType": "string", "minLength": 1, "maxLength": 100 },
                "description": { "bsonType": ["string", "null"] },      // nullable
                "latitude":    { "bsonType": "double", "minimum": -90, "maximum": 90 },
                "longitude":   { "bsonType": "double", "minimum": -180, "maximum": 180 },
                "capacity":    { "bsonType": "int", "minimum": 0 },     // 32-bit INT
                "active":      { "bsonType": "bool" },
                "tags":        { "bsonType": "array", "items": { "bsonType": "string" } },
                "created_at":  { "bsonType": "date" },                  // TIMESTAMP
            },
        },
    },
    indexes: vec![
        IndexModel::builder()
            .keys(doc! { "name": 1 })
            .options(
                IndexOptions::builder()
                    .name("stops_name_unique".to_owned())
                    .unique(true)
                    .build(),
            )
            .build(),
    ],
},
CollectionSpec {
    name: COUNTERS,
    validator: doc! {
        "$jsonSchema": {
            "bsonType": "object",
            "required": ["_id", "seq"],
            "properties": {
                "_id": { "bsonType": "string" },
                "seq": { "bsonType": "long" },
            },
        },
    },
    indexes: vec![],
},
```

With `"additionalProperties": false`, `_id` must be listed in `properties`, because every document has an `_id`.

### 2. Add a Rust struct

For example, in a new `db/stops.rs`. Register it in `db/mod.rs` with `pub mod stops;`.

```rust
use mongodb::{
    Database,
    bson::{DateTime, doc},
    options::ReturnDocument,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::schema::{COUNTERS, STOPS};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Stop {
    #[serde(rename = "_id")]
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub capacity: i32,
    pub active: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[schema(value_type = String, format = DateTime)] // how the date appears in OpenAPI
    pub created_at: DateTime,
}
```

### 3. Generate the IDs

MongoDB has no `AUTO_INCREMENT`. The standard replacement is a counter document that is incremented atomically. That's what the `counters` collection is for. It holds one document per sequence, e.g. `{ _id: "stops", seq: 2 }`.

```rust
#[derive(Deserialize)]
struct Counter {
    seq: i64,
}

/// Returns 1, 2, 3, ... for each sequence name. Atomic, so it's safe with concurrent requests.
pub async fn next_id(db: &Database, sequence: &str) -> mongodb::error::Result<i64> {
    let counter = db
        .collection::<Counter>(COUNTERS)
        .find_one_and_update(doc! { "_id": sequence }, doc! { "$inc": { "seq": 1_i64 } })
        .upsert(true)
        .return_document(ReturnDocument::After)
        .await?
        .expect("upsert always returns a document");
    Ok(counter.seq)
}

pub async fn create(
    db: &Database,
    name: String,
    latitude: f64,
    longitude: f64,
    capacity: i32,
) -> mongodb::error::Result<Stop> {
    let stop = Stop {
        id: next_id(db, STOPS).await?,
        name,
        description: None,
        latitude,
        longitude,
        capacity,
        active: true,
        tags: vec![],
        created_at: DateTime::now(),
    };
    db.collection::<Stop>(STOPS).insert_one(&stop).await?;
    Ok(stop)
}

pub async fn get(db: &Database, id: i64) -> mongodb::error::Result<Option<Stop>> {
    db.collection::<Stop>(STOPS).find_one(doc! { "_id": id }).await
}
```

If the IDs come from somewhere else (for example, data from the assignment that has its own IDs), skip the counter and set `id` yourself.

### 4. Expose it in the API (optional)

1. Write a handler with `#[utoipa::path(...)]`, like `get_team` in `main.rs`.
2. Register it in the `Router` and in `#[openapi(paths(...), components(schemas(...)))]` on `ApiDoc`.
3. Run `./update_api.sh` from the repository root. The frontend then gets a typed `getStop()` in `frontend/src/api/generated.ts`. CI fails if you forget.

### 5. Seed data (optional)

If some documents must always exist, add them in `seed.rs` with an **upsert**, like the team, so restarts don't create duplicates:

```rust
db.collection::<Document>(STOPS)
    .update_one(
        doc! { "_id": 1_i64 },
        doc! { "$set": { "name": "Central Station", /* ... */ } },
    )
    .upsert(true)
    .await?;
```

## Gotchas

- **Integer types are strict.** A `long` field rejects `int` and `double` values. Rust handles this through the struct types. In the Mongo shell, write `NumberLong(1)` and `NumberInt(30)`, because a plain `1` is stored as a double. Likewise, a `double` field rejects a stored integer: insert `50.0` from Rust (`f64`), never `50` from the shell.
- **Changing a validator** only checks future writes. Locally, existing documents that don't match can no longer be updated. Start fresh with `docker compose down -v`, the same as production, which always starts empty. If production data ever needed reshaping, you would add a data-fix step in `schema.rs` that runs before the validator is applied.
- **Renaming or removing a collection** in `collections()` doesn't drop the old one. That doesn't matter in production, where every deployment starts empty. Locally, use `docker compose down -v`.
- **MongoDB 4.4**: Tour de Cloud only runs 4.4, so stick to features available there. The shell inside the container is `mongo`, not `mongosh`.
