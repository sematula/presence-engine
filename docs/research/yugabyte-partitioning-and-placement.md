# YugabyteDB YSQL partitioning, uniqueness, tablet splitting, and placement

YSQL on YugabyteDB already shards every table into DocDB tablets. Declarative `PARTITION BY` is a separate SQL feature: it splits one logical table into child tables. Tablespaces then pin those tables, or their partitions, onto tablet servers that match a cloud, region, and zone. Presence currently runs unpartitioned Plume tables (`users`, `blogs`, `content`, `applications`, follows, and the rest) with serial/integer ids on `yugabytedb/yugabyte:2026.1.3.3-b3`. Architecture direction wants semantically meaningful partitioning dimensions identified early, without dedicated tablet-server pools now.

This note records what YugabyteDB v2026.1 actually supports, and which of those choices stay cheap if made later.

## Fetch

Fetched on 23 December 2026. Official docs at `https://docs.yugabyte.com/stable/` identify themselves as **v2026.1 STS**. `/preview/` redirects to `/stable/`. Versioned `/v2026.1/` returned 404; `/v2025.2/` exists. HTTP responses did not include `Last-Modified`. Page copyright is © 2026 YugabyteDB, Inc.

The running Presence container `presence-yugabyte-1` reported `PostgreSQL 15.12-YB-2026.1.3.3-b0`. Release notes date that build **16 December 2026**. Live checks used a throwaway database `yb_research_part`, then dropped it. Presence tables were not altered.

| Source | Revision / date | Status |
| --- | --- | --- |
| [YugabyteDB releases](https://docs.yugabyte.com/stable/releases/ybdb-releases/) | v2026.1 STS released 29 June 2026 | Version policy |
| [What's new in v2026.1](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) | v2026.1.3.3, 16 December 2026, build `2026.1.3.3-b3` | Matches Presence image |
| [Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/) | v2026.1 STS, fetched 23 December 2026 | Declarative RANGE/LIST/HASH, nested partitions, PK note |
| [CREATE TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_table/) | v2026.1 STS | `PARTITION BY`, tablespace, colocation, FK-on-partitioned-table rule |
| [CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/) | v2026.1 STS | Partitioned indexes, uniqueness, tablespace, concurrent-build limits |
| [ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/) | v2026.1 STS | `SET TABLESPACE`, PK rewrite, partition-key type change |
| [Primary keys](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/primary-key-ysql/) | v2026.1 STS | PK is the sharding key |
| [Secondary indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/secondary-indexes-ysql/) | v2026.1 STS | Indexes are global DocDB tables |
| [Indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/) | v2026.1 STS | Index sharding independent of the base table |
| [Unique indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/unique-index-ysql/) | v2026.1 STS | UNIQUE constraint creates a unique index |
| [Tablet splitting](https://docs.yugabyte.com/stable/architecture/docdb-sharding/tablet-splitting/) | v2026.1 STS | Automatic split phases; colocated tables cannot split |
| [Hash and range sharding](https://docs.yugabyte.com/stable/architecture/docdb-sharding/sharding/) | v2026.1 STS | Tablets vs SQL partitions |
| [Configurable data sharding](https://docs.yugabyte.com/stable/explore/going-beyond-sql/data-sharding/) | v2026.1 STS | Hash vs range; range tables start as one tablet |
| [Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/) | v2026.1 STS | Replica placement by cloud/region/zone |
| [CREATE TABLESPACE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_tablespace/) | v2026.1 STS | `replica_placement` JSON |
| [ALTER TABLESPACE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_tablespace/) | v2026.1 STS | Placement change is async |
| [Colocating tables](https://docs.yugabyte.com/stable/additional-features/colocation/) | v2026.1 STS | Colocation tablet, tablespaces, geo-partitioned colocated tables |
| [Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/) | v2026.1 STS | LIST partitions + tablespaces |
| [Geo-partitioning helper functions](https://docs.yugabyte.com/stable/api/ysql/exprs/geo_partitioning_helper_functions/) | v2026.1 STS | `yb_server_region()`, `yb_is_local_table()` |
| [Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/) | v2026.1 STS | Tablet, TServer, universe |
| [YB-TServer](https://docs.yugabyte.com/stable/architecture/yb-tserver/) | v2026.1 STS | Tablet servers host tablet peers |
| [Cluster topology](https://docs.yugabyte.com/stable/explore/going-beyond-sql/cluster-topology/) | v2026.1 STS | Node cloud/region/zone labels |
| [yb-tserver flags](https://docs.yugabyte.com/stable/reference/configuration/yb-tserver/) | v2026.1 STS | Split defaults; `yugabyted` shard default |
| [yb-master flags](https://docs.yugabyte.com/stable/reference/configuration/yb-master/) | v2026.1 STS | Split thresholds |
| [FAQ](https://docs.yugabyte.com/stable/faq/general/) | v2026.1 STS | Indexes not colocated with tables |
| [PostgreSQL extensions](https://docs.yugabyte.com/stable/additional-features/pg-extensions/) and [pg_partman](https://docs.yugabyte.com/stable/additional-features/pg-extensions/extension-pgpartman/) | v2026.1 STS | Pre-bundled partition manager |
| [Partitioning tables](https://docs.yugabyte.com/stable/develop/data-modeling/partitioning/) and [Partition data by time](https://docs.yugabyte.com/stable/develop/data-modeling/common-patterns/timeseries/partitioning-by-time/) | v2026.1 STS | YSQL-only; drop-old-data use |
| YugabyteDB source tag [`v2026.1.3.3`](https://github.com/yugabyte/yugabyte-db/tree/v2026.1.3.3), commit `5106bb324548a81ee3df3bbc939a70bc20e77e88` | [`indexcmds.c`](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/commands/indexcmds.c), [`tablecmds.c`](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/commands/tablecmds.c) | Unique/PK partition-key enforcement; partitioned PK change rejected |
| Live YSQL `2026.1.3.3-b3` on Presence | `SELECT version()`, DDL/DML in `yb_research_part`, `/varz` on ports 7000 and 9000 | First-party API of the running build |
| [PostgreSQL 15 declarative partitioning](https://www.postgresql.org/docs/15/ddl-partitioning.html) and [CREATE TABLE](https://www.postgresql.org/docs/15/sql-createtable.html) | PostgreSQL 15 docs, HTTP `Date` 23 December 2026 | Comparison only. YSQL reports PostgreSQL 15.12 |

## Short answer

1. **Declarative partitioning.** YSQL supports `PARTITION BY RANGE`, `LIST`, and `HASH`, including nested partitions. Each SQL partition is its own table. A regular table cannot become partitioned in place.
2. **Uniqueness.** On a partitioned table, every `PRIMARY KEY` and `UNIQUE` constraint, including unique indexes, **must include every partition-key column**. There is no global unique index that omits the partition key. Uniqueness of a serial `id` alone does not survive partitioning unless `id` remains unique only together with the partition key, or `id` itself is the partition key.
3. **Tablet splitting.** Automatic splitting is on by default and is driven by tablet size, not by application schema. Unpartitioned tables already split. Colocated tables cannot split.
4. **Placement.** Tablespaces place tablets by cloud/region/zone. Official docs do not define a YSQL object named “tablet-server pool”. Placement can be assigned later with `ALTER TABLE ... SET TABLESPACE`. Colocation is a separate, harder-to-reverse choice.
5. **Geo-partitioning.** Row-level geo placement is LIST partitioning plus a tablespace per partition. It needs a partition column on the row and a multi-region universe.
6. **Indexes.** Secondary indexes are global DocDB tables, sharded independently of the base table, unless colocated or copartitioned. On a partitioned table, an index on the parent creates a local index on each partition.
7. **Foreign keys.** A partitioned table can declare and be referenced by foreign keys. A reference **to** a partitioned table must use a PK/UNIQUE that includes the partition key, and the FK must list those columns.
8. **Retrofit.** Adding declarative partitioning later is a rewrite: new partitioned table, copy, swap. Adding a partition-key column is cheap only if uniqueness, primary keys, and foreign keys do not have to change. Changing those keys is expensive. Tablespaces and later geo placement are cheaper than changing keys.
9. **Four different layers.** SQL partitions, DocDB tablets, tablet-server placement, and separate universes are independent. Presence can keep the current unpartitioned schema and still grow through automatic tablet splitting.

## Four layers that are easy to mix up

These are different mechanisms.

| Layer | What it is | Who creates it | Presence today |
| --- | --- | --- | --- |
| SQL declarative partition | A child table of a `PARTITION BY` parent. RANGE, LIST, or HASH. Nested partitions allowed. | Application DDL | Not used |
| DocDB tablet | A shard of one table or index. Hash or range on the primary key / index key. Split automatically as data grows. | YugabyteDB | Already in use for every table |
| Tablet-server placement | Which YB-TServers hold tablet replicas. Tablespaces name cloud, region, zone, replica count, optional leader preference. | Cluster topology + tablespace DDL | Single local `yugabyted` universe; default `pg_default` spreads tablets across the cluster |
| Universe | One primary cluster plus optional read-replica clusters. xCluster replicates between universes. | Deployment | One local universe |

DocDB “splits table data into smaller pieces called tablets” and maps each row by primary key ([DocDB sharding](https://docs.yugabyte.com/stable/architecture/docdb-sharding/), [Hash and range sharding](https://docs.yugabyte.com/stable/architecture/docdb-sharding/sharding/)). A YB-TServer “hosts one or more tablet peers” ([YB-TServer](https://docs.yugabyte.com/stable/architecture/yb-tserver/)). A universe “comprises one primary cluster and zero or more read replica clusters” ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/)).

SQL partitioning does not replace tablets. Each partition is a table, and that table is itself sharded into tablets ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/), [Partition data by time](https://docs.yugabyte.com/stable/develop/data-modeling/common-patterns/timeseries/partitioning-by-time/)).

## 1. Declarative partitioning

YSQL supports range, list, and hash partitioning. Nested partitions are allowed; nested partitions have their own indexes, constraints, and defaults ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)). `CREATE TABLE` syntax accepts `PARTITION BY { RANGE | LIST | HASH }` ([CREATE TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_table/)). Partitioning is YSQL-only ([Partition data by time](https://docs.yugabyte.com/stable/develop/data-modeling/common-patterns/timeseries/partitioning-by-time/)).

On the running 2026.1.3.3 build, RANGE, LIST, HASH (`MODULUS`/`REMAINDER`), and LIST-then-RANGE nesting all succeeded.

The planner prunes partitions whose bounds cannot match the query ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)). Time partitioning is documented mainly as a way to drop old data by dropping a partition ([Partition data by time](https://docs.yugabyte.com/stable/develop/data-modeling/common-patterns/timeseries/partitioning-by-time/)). `pg_partman` is pre-bundled to create and manage time-based and serial-based partition sets ([PostgreSQL extensions](https://docs.yugabyte.com/stable/additional-features/pg-extensions/), [pg_partman](https://docs.yugabyte.com/stable/additional-features/pg-extensions/extension-pgpartman/)).

Yugabyte limitations relative to ordinary PostgreSQL use, from Yugabyte’s own pages:

- A regular table cannot become a partitioned table, and a partitioned table cannot become a regular table. Attach and detach are supported ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)).
- The primary key of a partitioned table “should always contain the partition key” ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)). Source and live YSQL treat this as a hard error; see section 2.
- `CREATE INDEX CONCURRENTLY` is not supported on partitioned tables. Concurrent builds require `CREATE INDEX ON ONLY`, per-partition indexes, then `ALTER INDEX ... ATTACH PARTITION` ([CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/)).
- Row-level triggers that use transition tables are not supported on partitioned tables ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)).
- Temporary and permanent relations cannot mix in one hierarchy. A default partition blocks adding a new partition if the default still holds matching rows ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)).
- Altering the type of a partition-key column is not supported, “limitation inherited from PostgreSQL” ([ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/)).
- Changing the primary key of a partitioned table is not implemented in v2026.1.3.3 source ([tablecmds.c](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/commands/tablecmds.c)).

PostgreSQL 15 states the same uniqueness rule and the same “cannot turn a regular table into a partitioned table” rule ([PostgreSQL 15 ddl-partitioning](https://www.postgresql.org/docs/15/ddl-partitioning.html)). PostgreSQL 15 also requires unique constraints in a multi-level hierarchy to include descendant partition keys ([PostgreSQL 15 CREATE TABLE](https://www.postgresql.org/docs/15/sql-createtable.html)). Yugabyte’s nested live test created a PK that included both LIST and RANGE keys.

Yugabyte docs do not publish a HASH-partition worked example on the partitioning overview page. HASH support is in `CREATE TABLE` syntax and succeeded on the live build.

## 2. Unique constraints and primary keys

On an **unpartitioned** table, a `UNIQUE` constraint or unique index is global for that table. Duplicate values are rejected ([Unique indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/unique-index-ysql/)). Live YSQL rejected a second row with the same `email` on an unpartitioned table.

On a **partitioned** table, uniqueness is enforced by per-partition indexes. Source comment: without the partition key in the unique key, “it would be possible to violate uniqueness by putting values that ought to be unique in different partitions.” The same comment: “We could lift this limitation if we had global indexes, but those have their own problems” ([indexcmds.c](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/commands/indexcmds.c)).

The enforced error is:

`unique constraint on partitioned table must include all partitioning columns`

Live 2026.1.3.3 rejected:

- `PRIMARY KEY (id)` on `PARTITION BY LIST (region)`
- `UNIQUE (id)` when the PK already included `region`
- `CREATE UNIQUE INDEX ... ON parent (id)` when `region` was the partition key
- `CREATE UNIQUE INDEX ... ON hash_parent (id)` when `bucket` was the HASH partition key

The same build accepted `PRIMARY KEY (id, region)` and `UNIQUE (id, region)`, then allowed `id = 1` in both `EU` and `US`. Duplicate `(1, 'EU')` was rejected.

If the partition key is an expression, UNIQUE and PRIMARY KEY on the partitioned table are rejected: “constraints cannot be used when partition keys include expressions” ([indexcmds.c](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/commands/indexcmds.c)). Live YSQL rejected `PRIMARY KEY (id, ts)` with `PARTITION BY RANGE ((ts::date))`.

A unique index on a **leaf partition** need not include the partition key. Live YSQL created `UNIQUE INDEX` on `l_eu (id)`. That uniqueness holds only inside that partition.

Yugabyte’s “global indexes” in the secondary-index docs mean independently sharded DocDB index tables, not PostgreSQL-style unique indexes that span SQL partitions ([Secondary indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/secondary-indexes-ysql/)). Those global index tables still cannot enforce a unique key that omits the partition key.

**Presence consequence.** Current serial/integer primary keys are globally unique while the tables stay unpartitioned. Partitioning later forces the PK and every UNIQUE constraint to include the partition key. Global uniqueness of `id` alone then depends on the partition key being determined by `id`, or on application checks. That is a schema and foreign-key change, not a tablet-count change.

## 3. Automatic tablet splitting

Tablet splitting reshards a table by presplit at create time, manual split, or automatic split when a size threshold is reached ([Tablet splitting](https://docs.yugabyte.com/stable/architecture/docdb-sharding/tablet-splitting/)). From version 2.18.0, automatic splitting is on by default. The same page says newly created hash-sharded tables then start with one tablet per node, with smaller defaults on small-CPU servers. Newly created range-sharded tables start with one tablet per cluster unless the table is presplit.

`yugabyted` always defaults `ysql_num_shards_per_tserver` to 1 ([yb-tserver flags](https://docs.yugabyte.com/stable/reference/configuration/yb-tserver/)). Presence starts Yugabyte with `bin/yugabyted`. Live `/varz` on this universe:

- `enable_automatic_tablet_splitting=true`
- `ysql_num_shards_per_tserver=1`
- low phase: fewer than 1 shard per node, split above 128 MiB
- high phase: fewer than 24 shards per node, split above 10 GiB
- force split above 100 GiB
- `outstanding_tablet_split_limit=0` (limit disabled)

The tablet-splitting narrative page still says `outstanding_tablet_split_limit` defaults to 1. The v2026.1 master-flag reference and this running cluster both show 0. Prefer the flag reference and the live cluster for this build.

Application schema does **not** have to anticipate splitting. Range-sharded tables “start out with a single shard” and “dynamically split” as data grows ([Hash and range sharding](https://docs.yugabyte.com/stable/architecture/docdb-sharding/sharding/), [Configurable data sharding](https://docs.yugabyte.com/stable/explore/going-beyond-sql/data-sharding/)). Splitting is how a small table becomes large without a SQL partition key.

Exceptions:

- Colocated tables cannot be split ([Tablet splitting](https://docs.yugabyte.com/stable/architecture/docdb-sharding/tablet-splitting/), [Colocating tables](https://docs.yugabyte.com/stable/additional-features/colocation/)).
- Tablet merging is not supported. Manual oversplitting is hard to undo ([Tablet splitting](https://docs.yugabyte.com/stable/architecture/docdb-sharding/tablet-splitting/)).
- Split is disabled for TTL tables, and during bootstrap for some xCluster tables ([Tablet splitting](https://docs.yugabyte.com/stable/architecture/docdb-sharding/tablet-splitting/)).

SQL partitions each split as their own tables. Docs do not give a separate split policy for partitions.

## 4. Tablespaces, tablet placement, and colocation

YSQL tablespaces reuse the PostgreSQL name for geo placement: replica count and distribution across clouds, regions, and zones ([Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/), [CREATE TABLESPACE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_tablespace/)). Default tablespace `pg_default` “spreads the tablets of the table evenly across the cluster” ([CREATE TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_table/)).

A partition inherits tablespaces from its parent unless the partition DDL names a tablespace ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)). Geo-partitioning examples assign a tablespace on each `PARTITION OF` ([Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/)).

Placement can change after create. `ALTER TABLE ... SET TABLESPACE` starts asynchronous tablet movement; reads and writes remain correct during the move ([ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/), [Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/)). `ALTER TABLESPACE` changes placement for every object in that tablespace, and the new placement must be satisfiable by current tablet servers if the tablespace is already in use ([ALTER TABLESPACE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_tablespace/)).

Indexes can live in a different tablespace from the table. Docs show duplicate indexes placed near users in different regions ([Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/)).

**Dedicated tablet-server pools.** The fetched v2026.1 docs and sitemap do not define a YSQL or cluster object called a tablet-server pool. Placement is by node labels `cloud`, `region`, and `zone` ([Cluster topology](https://docs.yugabyte.com/stable/explore/going-beyond-sql/cluster-topology/)). Isolating a table onto a subset of servers means giving those servers distinct placement labels and pointing a tablespace at those labels. That is a deployment topology, not a schema prerequisite.

**Colocation.** Colocated tables share one colocation tablet per database, or per tablespace tablegroup ([Colocating tables](https://docs.yugabyte.com/stable/additional-features/colocation/)). Default cluster flag `ysql_colocate_database_by_default` is false; live Presence matches that. A table cannot be colocated unless its database is colocated ([CREATE TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_table/)). Changing colocation requires creating a new table and copying data, with downtime proportional to table size ([Colocating tables](https://docs.yugabyte.com/stable/additional-features/colocation/)). Colocated geo-partitioned tables are supported: each partition can sit in its own tablespace and colocation group.

Colocation is aimed at small datasets, typically under 50 GB, or at many small tables beside a few large ones that opt out ([Colocating tables](https://docs.yugabyte.com/stable/additional-features/colocation/)). Presence’s growing actor and content tables are a poor fit for default colocation, because colocated tables cannot split.

## 5. Geo-partitioning and row-level geo placement

Row-level geo-partitioning is two steps: declarative partitions, then a tablespace per partition ([Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/)). The documented pattern is `PARTITION BY LIST` on a region column. Each row’s partition-column value chooses the partition, and the partition’s tablespace chooses the geography.

Helper functions: `yb_server_region()`, `yb_server_zone()`, `yb_server_cloud()`, `yb_is_local_table(oid)` ([Geo-partitioning helpers](https://docs.yugabyte.com/stable/api/ysql/exprs/geo_partitioning_helper_functions/)). The geo-partitioning tutorial notes that `geo_partition` can default to `yb_server_region()`.

A new geography is added by creating a tablespace and a new LIST partition. Old geographies can be dropped with the partition ([Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/)). Latency-optimized and locality-optimized tutorials use the same LIST-plus-tablespace pattern ([Partitioning tables](https://docs.yugabyte.com/stable/develop/data-modeling/partitioning/)).

This needs a universe whose tablet servers actually span those regions. A single-node local Presence universe cannot pin rows to EU vs US. Adding the partition **column** early is cheap. Creating the multi-region topology and tablespaces can wait.

## 6. Secondary indexes

In YugabyteDB, indexes are global DocDB tables, split into tablets and distributed like tables. Unless the index is colocated or copartitioned, index sharding follows the index key and is independent of the base table ([Secondary indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/secondary-indexes-ysql/), [FAQ](https://docs.yugabyte.com/stable/faq/general/)). Primary-key indexes live in the main table ([CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/)).

On a partitioned table, `CREATE INDEX` on the parent creates a matching index on every partition, in the default tablespace unless overridden. Geo-partitioning docs tell you to create the index on each partition when each index needs that partition’s tablespace ([CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/), [Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/)).

Unique indexes on a partitioned parent must include the partition key (section 2). Non-unique indexes need not: live YSQL created `CREATE INDEX l_id_idx ON l (id)` on a LIST-partitioned parent.

If the table is colocated, its indexes are colocated; otherwise they are not ([CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/)).

Creating a secondary index later is supported. On a large table it is an online backfill if done concurrently; partitioned parents cannot use `CONCURRENTLY` directly ([CREATE INDEX](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_index/)).

## 7. Foreign keys involving partitioned tables

A foreign key can reference a partitioned table, and a partitioned table can declare a foreign key. A reference to a partitioned table is allowed only through a primary key or UNIQUE constraint that includes every column of that table’s partition key. The foreign key must list those columns as well ([CREATE TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_table/)).

Live 2026.1.3.3:

- `REFERENCES fk_parent(id)` failed with `there is no unique constraint matching given keys for referenced table "fk_parent"` when `fk_parent` was partitioned by `region` with `PRIMARY KEY (id, region)`.
- `REFERENCES fk_parent(id, region)` succeeded.
- A partitioned child table could reference an unpartitioned parent’s `PRIMARY KEY (id)`.

If Presence later partitions `users` by a new column, every FK that currently references `users(id)` must become a composite reference, or `users` must keep an unpartitioned unique key that FKs can target. The second option is unavailable on a partitioned parent unless that unique key includes the partition key.

## 8. Migration and retrofit cost

**Cannot convert in place.** Docs: “A regular table cannot become a partitioned table, just as a partitioned table cannot become a regular table.” Attach/detach of a same-schema table is allowed ([Table partitioning](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/partitions/)). Live YSQL: `ALTER TABLE plain PARTITION BY LIST (region)` failed with `syntax error at or near "PARTITION"`. PostgreSQL 15 states the same conversion ban ([PostgreSQL 15 ddl-partitioning](https://www.postgresql.org/docs/15/ddl-partitioning.html)).

**Attach path.** An existing regular table can be attached as a partition of an already partitioned parent. Live attach of a populated child succeeded. PostgreSQL 15 says attach scans the table to validate the partition constraint unless a matching `CHECK` already exists ([PostgreSQL 15 ddl-partitioning](https://www.postgresql.org/docs/15/ddl-partitioning.html)). Yugabyte docs mention attach but do not describe that scan cost. Treat attach as a possible rewrite-class operation on large tables until measured on this build.

**Adding a partition-key column after the fact.** `ADD COLUMN` with a non-volatile default does not rewrite ([ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/)). Live `ADD COLUMN region text` succeeded. That only stores the dimension. It does not partition the table, and it does not change uniqueness.

**Changing the primary key.** Adding or dropping a primary key rewrites the table and its indexes ([ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/), [Primary keys](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/primary-key-ysql/)). Live `ALTER TABLE nopk ADD PRIMARY KEY (id)` warned that concurrent DML may be inconsistent. After a table is partitioned, changing its primary key is not implemented in this source tag.

**Practical retrofit of today’s Presence tables:**

1. Create a new partitioned parent whose PK/UNIQUE keys include the partition key.
2. Create partitions, optionally with tablespaces.
3. Copy or attach data.
4. Recreate secondary indexes.
5. Rewrite every foreign key that referenced the old unique key.
6. Swap names and drop the old table.

That is a full data migration. Docs do not give a time or size formula.

### Cheap early vs expensive later

| Choice | Cheap to decide early | Cost to retrofit |
| --- | --- | --- |
| Leave tables unpartitioned | Yes. Automatic tablet splitting already scales unpartitioned tables. | Low, until a SQL partition key is required |
| Record candidate partition dimensions as ordinary columns | Yes. `ADD COLUMN` with a constant default is cheap. | Low for the column; high if keys and FKs must change with it |
| Keep current serial PK and global UNIQUE without a partition key | Yes, while tables stay unpartitioned | High if those tables later become partitioned |
| Create SQL partitions now | Only if drop-old-data, pruning, or geo placement is needed now | High: new tables, copy, index rebuild, FK rewrite |
| Tablespaces / later dedicated placement | Can wait. `SET TABLESPACE` moves tablets asynchronously | Medium: data movement, needs matching tablet-server labels |
| Multi-region geo-partitioning | Partition column can wait as a nullable/ordinary column only if uniqueness is unchanged | High if keys must change; topology is a deployment project |
| Colocate a database or table | Do not colocate tables expected to grow large | High: copy to a new table; colocated tables cannot split |
| Rely on automatic tablet splitting | Yes. No schema anticipation required | Low. Do not manually oversplit; merge is unsupported |
| Separate universes | Independent of schema | Deployment/replication project, not a YSQL partition |

## 9. What Presence can defer

Presence can keep the inherited unpartitioned schema. Automatic tablet splitting does not require a SQL partition key. Dedicated placement pools are unnecessary until there are tablet servers with distinct placement labels.

The expensive early decision is uniqueness. If a future partition key is likely, any UNIQUE or PRIMARY KEY that would have to survive partitioning must be designed with that column in mind, or the later migration must accept composite keys and composite foreign keys. Identifying the dimension as a column is cheap. Changing `users.id` from a global unique key to `(id, partition_key)` after data and FKs exist is not.

## Unknowns

Primary sources were silent, or only partly explicit, on these points:

- Yugabyte docs never use the phrase “tablet-server pool”. Whether operators isolate servers only by cloud/region/zone labels is inferred from tablespace placement, not stated as a pool API.
- Yugabyte docs do not give a HASH `PARTITION BY` worked example, nested-partition uniqueness rules, or attach-scan cost. HASH, nesting, and uniqueness were confirmed on live 2026.1.3.3; attach-scan cost was not measured.
- The tablet-splitting page and the master-flag page disagree on the default of `outstanding_tablet_split_limit`. Live 2026.1.3.3 uses 0.
- Docs do not say whether each SQL partition’s tablets split with the same thresholds as a standalone table. The architecture implies they do, because each partition is a table.
- Docs do not quantify rewrite time for converting a large unpartitioned table.
- PostgreSQL 15 multi-level unique-key wording was not restated on a Yugabyte page. Live nesting used a PK that included both partition keys.
- No Yugabyte page documents a global unique index that omits the partition key. Source and live YSQL reject it.
