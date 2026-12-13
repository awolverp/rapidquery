Across the four dialects that support `CREATE TYPE` (**Oracle**, **MS SQL**, **PostgreSQL**, and **DuckDB**), six core capabilities appear in at least three dialects—either natively or via standard workarounds.

| Feature                        | Oracle                                      | MS SQL (T-SQL)                         | PostgreSQL                           | DuckDB                                      |
| ------------------------------ | ------------------------------------------- | -------------------------------------- | ------------------------------------ | ------------------------------------------- |
| **1. Schema-Qualified Name**   | **Native** (`schema.name`)                  | **Native** (`schema.name`)             | **Native** (`schema.name`)           | **Native** (`[cat.]schema.name`)            |
| **2. Composite / Struct Type** | **Native** (`AS OBJECT (...)`)              | **Trick** (1-row `AS TABLE (...)`)     | **Native** (`AS (...)`)              | **Native** (`AS STRUCT (...)`)              |
| **3. Collection / List Type**  | **Native** (`AS TABLE OF` / `VARRAY`)       | **Native** (`AS TABLE (...)`)          | **Trick** (Auto `type[]` / `DOMAIN`) | **Native** (`AS type[]`)                    |
| **4. Scalar Type Alias**       | **Trick** (1-field `OBJECT` / `DOMAIN`)     | **Native** (`FROM base_type`)          | **Trick** (`CREATE DOMAIN`)          | **Native** (`AS base_type`)                 |
| **5. Enumerated Type**         | **Trick** (23ai `DOMAIN` / `OBJECT`)        | **Trick** (`FROM` + `CHECK` / `TABLE`) | **Native** (`AS ENUM (...)`)         | **Native** (`AS ENUM (...)`)                |
| **6. Idempotent Creation**     | **Native** (`OR REPLACE` / `IF NOT EXISTS`) | **Trick** (`IF TYPE_ID(...) IS NULL`)  | **Trick** (`DO $$ ... EXCEPTION`)    | **Native** (`OR REPLACE` / `IF NOT EXISTS`) |

---

## Recommended Core Grammar for Your Query Engine

If you want your query engine to cleanly unify these dialects without carrying legacy quirks, this minimal grammar covers all six common features:

```sql
CREATE [ OR REPLACE ] TYPE [ IF NOT EXISTS ] [ schema_name. ] type_name
AS {
      base_type                                     -- Scalar Alias
    | base_type[]                                   -- Collection / List
    | ENUM ( 'label' [, ...] )                      -- Enumerated Type
    | STRUCT ( field_name data_type [, ...] )       -- Composite / Record
} ;

```

---

## Full Examples by Dialect

Each script below implements the exact same four domain types in an `app` schema—with idempotent creation:

1. `address_t`: Composite/struct (`street`, `city`)
2. `tag_list_t`: Collection of strings
3. `email_t`: Scalar alias for a string
4. `status_t`: Enum (`'pending'`, `'active'`, `'closed'`)

### 1. Oracle

```sql
-- 1. Composite / Struct (Native + Native OR REPLACE)
CREATE OR REPLACE TYPE app.address_t AS OBJECT (
    street VARCHAR2(100),
    city   VARCHAR2(50)
);
/

-- 2. Collection / List (Native)
CREATE OR REPLACE TYPE app.tag_list_t AS TABLE OF VARCHAR2(50);
/

-- 3. Scalar Alias (Trick: single-attribute Object type; or CREATE DOMAIN in 23ai)
CREATE OR REPLACE TYPE app.email_t AS OBJECT (
    val VARCHAR2(255)
);
/

-- 4. Enum (Trick: Oracle 23ai Domain with CHECK; pre-23ai uses an Object with a validating constructor)
CREATE DOMAIN IF NOT EXISTS app.status_t AS VARCHAR2(20)
    CONSTRAINT status_chk CHECK (VALUE IN ('pending', 'active', 'closed'));

```

### 2. MS SQL (SQL Server / T-SQL)

```sql
-- 1. Composite / Struct (Trick: Table Type used as a single-row record)
IF TYPE_ID(N'app.address_t') IS NULL
CREATE TYPE app.address_t AS TABLE (
    street VARCHAR(100),
    city   VARCHAR(50)
);
GO

-- 2. Collection / List (Native: single-column Table Type)
IF TYPE_ID(N'app.tag_list_t') IS NULL
CREATE TYPE app.tag_list_t AS TABLE (
    val VARCHAR(50) NOT NULL
);
GO

-- 3. Scalar Alias (Native)
IF TYPE_ID(N'app.email_t') IS NULL
CREATE TYPE app.email_t FROM VARCHAR(255) NOT NULL;
GO

-- 4. Enum (Trick: Table Type with CHECK constraint, or Alias Type + table-level CHECK)
IF TYPE_ID(N'app.status_t') IS NULL
CREATE TYPE app.status_t AS TABLE (
    val VARCHAR(20) NOT NULL CHECK (val IN ('pending', 'active', 'closed'))
);
GO

```

### 3. PostgreSQL

```sql
-- Idempotency Trick: wrap CREATE TYPE in a DO block catching duplicate_object
DO $$
BEGIN
    -- 1. Composite / Struct (Native)
    CREATE TYPE app.address_t AS (
        street TEXT,
        city   TEXT
    );
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- 2. Collection / List (Trick: CREATE DOMAIN over an array; PG also auto-creates app.address_t[])
DO $$
BEGIN
    CREATE DOMAIN app.tag_list_t AS TEXT[];
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- 3. Scalar Alias (Trick: CREATE DOMAIN)
DO $$
BEGIN
    CREATE DOMAIN app.email_t AS VARCHAR(255) NOT NULL;
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- 4. Enum (Native)
DO $$
BEGIN
    CREATE TYPE app.status_t AS ENUM ('pending', 'active', 'closed');
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

```

### 4. DuckDB

```sql
-- 1. Composite / Struct (Native + Native OR REPLACE)
CREATE OR REPLACE TYPE app.address_t AS STRUCT (
    street VARCHAR,
    city   VARCHAR
);

-- 2. Collection / List (Native: alias to a list type)
CREATE OR REPLACE TYPE app.tag_list_t AS VARCHAR[];

-- 3. Scalar Alias (Native)
CREATE OR REPLACE TYPE app.email_t AS VARCHAR;

-- 4. Enum (Native)
CREATE OR REPLACE TYPE app.status_t AS ENUM ('pending', 'active', 'closed');

```
