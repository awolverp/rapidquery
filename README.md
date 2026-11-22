# RapidQuery

**RapidQuery: Fast, easy-to-use SQL query builder for Python**

RapidQuery gives you **one clear Python syntax** that generates correct SQL for every supported dialect.
It is written in Rust for speed, but designed so you rarely need to think about dialect differences or write raw SQL.

> [!WARNING]
> This branch (`refactor/custom-engine`) is under active development and incomplete.

## Goals

- **One syntax, all dialects** — Write queries once. RapidQuery tries emit valid SQL for PostgreSQL, MySQL, SQLite, and others without dialect-specific quirks leaking into your code, whenever possible. You really rarely need to think about dialect differences.
- **Speed without complexity** — The core is a custom Rust engine (no heavy external query builders) so construction stays fast, while the Python API stays simple and predictable.
- **SQL that doesn’t break** — Prefer Standard SQL or features supported by at least three dialects. Dialect-specific behavior is opt-in and explicit.
- **Pythonic and type-friendly** — Clear method chaining, good stubs (`.pyi`), and documentation that shows real usage.

Performance remains a priority, but it is no longer the only one. Ease of use and cross-dialect correctness are now first-class.

## TODO

ASTs until being merged into default branch.

### DDL

- **Schemas**
  - [x] CreateSchema
  - [x] DropSchema

- **Tables**
  - [x] CreateIndex
  - [x] DropIndex
  - [x] Column
  - [x] CreateTable
  - [ ] AlterTable
  - [ ] DropTable

- **Views**
  - [ ] CreateView
  - [ ] DropView

- **Custom types**
  - [ ] CreateType
  - [ ] AlterType
  - [ ] DropType

- **Sequences**
  - [ ] CreateSequence
  - [ ] AlterSequence
  - [ ] DropSequence

- **Functions**
  - [ ] CreateFunction
  - [ ] DropFunction

### DCL

- [ ] Grant
- [ ] Revoke

### DML

- [ ] Insert
- [ ] Update
- [ ] Delete
- [ ] Merge
- [ ] TruncateTable
- [ ] Select

### TCL

- **Transactions**
  - [ ] Transaction

- **Savepoints**
  - [ ] Savepoint

## Development

Contributor setup and review rules are in [CONTRIBUTING.md](./CONTRIBUTING.md).
