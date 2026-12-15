Two of the six dialects (**MySQL** and **SQLite**) do not support `DROP SEQUENCE` at all. Among the four that do, grammar differs on `IF EXISTS`, multi-object drops, name qualification, and `CASCADE | RESTRICT` support.

| Dialect            | Supported | `IF EXISTS` | Multiple Sequences | `CASCADE` / `RESTRICT` | Max Name Qualification    |
| ------------------ | --------- | ----------- | ------------------ | ---------------------- | ------------------------- |
| **Oracle**         | Yes       | Yes (23ai+) | No                 | No                     | `schema.sequence`         |
| **MySQL**          | **No**    | —           | —                  | —                      | —                         |
| **MS SQL (T-SQL)** | Yes       | Yes (2016+) | Yes                | No                     | `db.schema.sequence`      |
| **PostgreSQL**     | Yes       | Yes         | Yes                | Yes                    | `schema.sequence`         |
| **SQLite**         | **No**    | —           | —                  | —                      | —                         |
| **DuckDB**         | Yes       | Yes         | No                 | Yes                    | `catalog.schema.sequence` |

---

### 1. Oracle

```sql
DROP SEQUENCE [ IF EXISTS ] [ schema. ] sequence_name ;

```

- **Qualification:** Optional `schema.` prefix; defaults to the current user's schema.
- **`IF EXISTS`:** Prevents an error if the sequence does not exist (supported in modern Oracle releases; older versions like 19c/21c without the backport/23ai omit it).
- **Restrictions:** Only one sequence can be dropped per statement. Neither `CASCADE` nor `RESTRICT` is supported.

---

### 2. MySQL

**Not supported.** MySQL does not have standalone `SEQUENCE` objects or a `DROP SEQUENCE` statement; it uses `AUTO_INCREMENT` columns instead.

> **MariaDB caveat:** MariaDB (a MySQL fork) _does_ implement sequences with the grammar:
>
> ```sql
> DROP [ TEMPORARY ] SEQUENCE [ IF EXISTS ] [ /*COMMENT TO SAVE*/ ] sequence_name [, sequence_name ] ... ;
>
> ```
>
> Do not confuse MariaDB's syntax with MySQL's.

---

### 3. MS SQL (SQL Server / T-SQL)

```sql
DROP SEQUENCE [ IF EXISTS ]
    { database_name.schema_name.sequence_name
    | schema_name.sequence_name
    | sequence_name } [ ,...n ] [ ; ]

```

- **Qualification:** Supports 1-part (`sequence_name`), 2-part (`schema_name.sequence_name`), or 3-part (`database_name.schema_name.sequence_name`) names.
- **`IF EXISTS`:** Available starting in SQL Server 2016 (13.x).
- **Multiple objects:** Accepts a comma-separated list of sequences.
- **Restrictions:** Does not support `CASCADE` or `RESTRICT`.

---

### 4. PostgreSQL

```sql
DROP SEQUENCE [ IF EXISTS ] name [, ...] [ CASCADE | RESTRICT ] ;

```

- **Qualification:** `name` may be optionally schema-qualified (`[ schema_name. ] sequence_name`).
- **Multiple objects:** Accepts a comma-separated list of sequences.
- **Dependencies:** `RESTRICT` (the default) refuses to drop the sequence if any objects depend on it; `CASCADE` automatically drops dependent objects (such as table columns or defaults referencing it).

---

### 5. SQLite

**Not supported.** SQLite has no `SEQUENCE` object and no `DROP SEQUENCE` statement. Auto-incrementing behavior is handled per table via `INTEGER PRIMARY KEY AUTOINCREMENT`, which is tracked internally in the `sqlite_sequence` system table.

---

### 6. DuckDB

```sql
DROP SEQUENCE [ IF EXISTS ] [ [ catalog_name. ] schema_name. ] sequence_name [ CASCADE | RESTRICT ] ;

```

- **Qualification:** Supports 1-part (`sequence_name`), 2-part (`schema_name.sequence_name`), or 3-part (`catalog_name.schema_name.sequence_name`) names.
- **Dependencies:** Defaults to `RESTRICT` (errors if dependent objects exist); `CASCADE` drops dependent objects along with the sequence.
- **Restrictions:** Drops a single sequence per statement (no comma-separated list).
