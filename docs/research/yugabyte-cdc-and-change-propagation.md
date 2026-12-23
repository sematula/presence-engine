# YugabyteDB CDC and reliable change propagation

Presence Engine stores YSQL on `yugabytedb/yugabyte:2026.1.3.3-b3`. Architecture direction prefers: validate, commit to Yugabyte, reliably communicate the committed change, update projections, and track checkpoints. Uncoordinated dual writes are out of scope. BaseX is a possible later projection engine. This note records what YugabyteDB itself documents for change-data-capture and related propagation, and how those mechanisms sit beside a transactional outbox. It does not recommend implementing CDC now.

Stable YugabyteDB documentation on the fetch date is the **v2026.1 STS** series. Release notes list **v2026.1.3.3** (16 December 2026, build `2026.1.3.3-b3`) as a YugabyteDB Anywhere-only release with no YugabyteDB changes. PostgreSQL 15 pages are cited only where YugabyteDB states compatibility with that PostgreSQL model.

## Fetch

Fetched on **23 December 2026**. Official docs were read as published Markdown (`*.md`) plus HTML `dateModified` where noted. Source was read at Git tag `v2026.1.3.3`.

| Source | Revision / date | What it owns |
| --- | --- | --- |
| [Change data capture (CDC)](https://docs.yugabyte.com/stable/additional-features/change-data-capture/) | v2026.1 stable. HTML `dateModified` 2026-06-29 | Three CDC methods and EA/TP marks |
| [CDC using PostgreSQL replication protocol](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/) | `dateModified` 2026-12-15 | Logical-replication guarantees and limitations |
| [Key concepts](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/) | `dateModified` 2026-12-15 | Slots, plugins, LSN, replica identity, snapshot |
| [Slot behavior by version](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/slot-behavior-by-version/) | `dateModified` 2026-12-15 | Slot, schema, and publication behavior vs PostgreSQL 15 |
| [Advanced topics](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-topic/) | `dateModified` 2026-12-11 | Schema evolution, rewrite/TRUNCATE/DROP, snapshot SQL |
| [Best practices](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/best-practices/) | `dateModified` 2026-09-16 | Parallel slots, Kafka fan-out, topic reuse |
| [Advanced configuration](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-configuration/) | `dateModified` 2026-12-02 | Retention flags, compaction barriers |
| [Get started (logical replication)](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/get-started/) | `dateModified` 2026-10-29 | Connector tutorial; sample `ysqlsh` banner `15.2-YB-2026.1.3.3-b0` |
| [YugabyteDB connector](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/) | `dateModified` 2026-11-24 | Debezium logical-replication connector, snapshots, delivery |
| [YugabyteDB connector properties](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector-properties/) | Fetched 23 December 2026 | `plugin.name`, `snapshot.mode` |
| [Upgrade the connector](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/upgrade-connector/) | Fetched 23 December 2026 | Offsets, re-snapshot, idempotent sinks |
| [Monitor (logical replication)](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/monitor/) | Fetched 23 December 2026 | Slot views, lag, CDC metrics |
| [CDC using gRPC replication protocol](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/) | `dateModified` 2026-10-29 | gRPC CDC overview and limitations |
| [Get started (gRPC)](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/) | `dateModified` 2026-12-02 | Stream creation, ports, retention, serialization |
| [YugabyteDB gRPC Connector](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/debezium-connector-yugabytedb/) | `dateModified` 2026-11-24 | gRPC connector snapshots, checkpoints, delivery |
| [CDC using Apache Flink CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/) | `dateModified` 2026-06-29 | Flink CDC, TP, unsupported cases |
| [Explore: Change data capture](https://docs.yugabyte.com/stable/explore/change-data-capture/) | `dateModified` 2026-06-29 | `pg_recvlogical` custom-consumer example |
| [Architecture: CDC using PostgreSQL protocol](https://docs.yugabyte.com/stable/architecture/docdb-replication/cdc-logical-replication/) | `dateModified` 2026-12-11 | CDC service, virtual WAL, commit-time order |
| [Architecture: CDC using gRPC protocol](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/) | `dateModified` 2026-09-17 | gRPC streams, per-tablet order, at-least-once |
| [Release versioning](https://docs.yugabyte.com/stable/releases/versioning/) | `dateModified` 2025-12-19 | TP / EA / GA |
| [YugabyteDB releases](https://docs.yugabyte.com/stable/releases/ybdb-releases/) | `dateModified` 2026-09-28 | v2026.1 STS released 29 June 2026 |
| [v2026.1 release notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) | `dateModified` 2026-12-16 | CDC features in 2026.1; 2026.1.3.3 notes |
| [CDC connector releases](https://docs.yugabyte.com/stable/releases/cdc-connector/) | `dateModified` 2026-11-24 | Connector JARs published separately |
| [Logical replication connector releases](https://docs.yugabyte.com/stable/releases/cdc-connector/logical-replication/) | Fetched 23 December 2026 | Latest listed JAR `dz.2.5.2.yb.2026.1.3.0.1` (19 November 2026) |
| [gRPC connector releases](https://docs.yugabyte.com/stable/releases/cdc-connector/grpc/) | Fetched 23 December 2026 | Latest listed JAR `dz.1.9.5.yb.grpc.2026.1.2.0.3` (5 November 2026) |
| [yb-admin CDC commands](https://docs.yugabyte.com/stable/admin/yb-admin/) | Fetched 23 December 2026 | Legacy stream commands; transactional CDC TP |
| [CREATE_REPLICATION_SLOT](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/streaming_create_repl_slot/) | `dateModified` 2026-12-04 | Slot creation syntax |
| [YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/yb-tserver/) | Fetched 23 December 2026 | CDC retention and before-image flags |
| [Isolation levels](https://docs.yugabyte.com/stable/explore/transactions/isolation-levels/) | `dateModified` 2026-11-21 | YSQL isolation |
| [Explicit locking](https://docs.yugabyte.com/stable/explore/transactions/explicit-locking/) | `dateModified` 2026-10-08 | `SKIP LOCKED` queue-like use |
| [Concurrency control](https://docs.yugabyte.com/stable/architecture/transactions/concurrency-control/) | `dateModified` 2026-10-23 | `SKIP LOCKED` unsupported in Serializable |
| [Synchronize snapshots](https://docs.yugabyte.com/stable/explore/ysql-language-features/advanced-features/snapshot-synchronization/) | Fetched 23 December 2026 | `pg_export_snapshot` |
| [Deploy on Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/) | Fetched 23 December 2026 | Kubernetes deploy index; no CDC subsection |
| [Kubernetes best practices](https://docs.yugabyte.com/stable/deploy/kubernetes/best-practices/) | Fetched 23 December 2026 | Storage guidance; silent on CDC |
| [CDC observability (YugabyteDB Anywhere)](https://docs.yugabyte.com/stable/yugabyte-platform/alerts-monitoring/cdc-observability/) | Fetched 23 December 2026 | YSQL-only CDC slots |
| [YugabyteDB Aeon CDC](https://docs.yugabyte.com/stable/yugabyte-cloud/cloud-clusters/aeon-cdc/) | Fetched 23 December 2026 | Aeon slot limits; not the local Compose path |
| [Debezium and CDC](https://docs.yugabyte.com/stable/integrations/cdc/debezium/) | `dateModified` 2026-12-11 | gRPC connector local tutorial |
| [Kafka environments](https://docs.yugabyte.com/stable/develop/tutorials/cdc-tutorials/) | Fetched 23 December 2026 | MSK, Event Hubs, Confluent Cloud, Redpanda |
| [PostgreSQL 15 logical replication](https://www.postgresql.org/docs/15/logical-replication.html) | PostgreSQL 15 docs, `article:published_time` 2026-11-12 | Compatibility target named by Yugabyte |
| [PostgreSQL 15 logical decoding concepts](https://www.postgresql.org/docs/15/logicaldecoding-explanation.html) | Same | Slot replay and duplicate handling |
| [PostgreSQL 15 output plugins](https://www.postgresql.org/docs/15/logicaldecoding-output-plugin.html) | Same | Plugin callback model |
| [PostgreSQL 15 replication protocol](https://www.postgresql.org/docs/15/protocol-replication.html) | Same | Streaming protocol named by Yugabyte |
| [PostgreSQL 15 logical streaming protocol](https://www.postgresql.org/docs/15/protocol-logical-replication.html) | Same | Logical protocol named by Yugabyte |
| [PostgreSQL 15 replication origins](https://www.postgresql.org/docs/15/replication-origins.html) | Same | Origins model named by Yugabyte |
| [yugabyte-db `v2026.1.3.3`](https://github.com/yugabyte/yugabyte-db/tree/v2026.1.3.3) | Tag `v2026.1.3.3` | `wal2json`, `pgoutput`, `yboutput` plugin load |
| Presence `compose.yaml` | Local tree | Image `2026.1.3.3-b3`; published ports 5433, 15433, 7000, 9000 |

The docs sitemap on the fetch date had no page whose URL contained `outbox` or `wal2json`. `wal2json` is documented on the logical-replication key-concepts page.

## Short answer

YugabyteDB CDC is a **YSQL** feature. Both documented CDC protocols state that **YCQL tables are not supported**. On v2026.1 the documented methods are PostgreSQL logical replication (**EA**), native gRPC replication (**EA**), and Apache Flink CDC (**TP**). Logical replication is the PostgreSQL-compatible path: publications, replication slots, and output plugins `yboutput`, `pgoutput`, `test_decoding`, and `wal2json`. Physical replication is not supported.

Logical replication delivers **per-slot commit order**, **at-least-once** delivery, and **no gaps** in the change stream. After a restart the whole unacknowledged transaction is retransmitted. Clients must treat repeats as duplicates. gRPC CDC orders changes **per tablet**, not across tablets, and is also at-least-once. Connector docs add that Debezium is exactly-once only while operating normally, and at-least-once after a fault. Reconstructible projections therefore need **idempotent** apply, a durable **checkpoint** (slot LSN / Kafka offsets, or gRPC stream checkpoints), and a plan for **re-snapshot** if a slot or stream expires. Default CDC retention is **8 hours** (maximum documented **24 hours** from v2024.2.1).

YugabyteDB does **not** document a transactional outbox. YSQL transactions, isolation levels, and `FOR UPDATE SKIP LOCKED` (unsupported under Serializable) are the documented pieces an application outbox would use. CDC can later capture an outbox table, or capture domain tables directly. Choosing CDC can wait if the write path already commits the source of truth in Yugabyte and projections can be rebuilt from that committed state. Waiting does **not** preserve a historical CDC replay: a slot streams only changes committed after the slot exists, and WAL older than the retention window is gone.

## 1. Yugabyte CDC: YSQL vs YCQL, maturity, formats, ordering, delivery, snapshot

### APIs and maturity

The CDC landing page lists three methods ([CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/)):

- **PostgreSQL Replication Protocol**, marked [EA](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity). Publications, the YugabyteDB Connector on Kafka Connect, replication slots.
- **YugabyteDB gRPC Replication Protocol**, marked EA. A change stream, then the gRPC Connector on Kafka Connect.
- **Apache Flink CDC**, marked [TP](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity). Flink reads the logical replication stream.

[Release versioning](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity) defines EA as supported, typically not enabled by default, with production use recommended to be validated with Yugabyte. TP is unsupported by Customer Support and may change. Features in a stable release are GA unless marked otherwise. The CDC pages mark the two replication protocols EA and Flink TP.

Logical replication CDC is supported from **v2024.1.1** ([Get started](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/get-started/), [Explore CDC](https://docs.yugabyte.com/stable/explore/change-data-capture/)).

Both protocol limitation lists say **YCQL tables aren't currently supported**, citing issue [#11320](https://github.com/yugabyte/yugabyte-db/issues/11320) ([logical replication limitations](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#limitations), [gRPC limitations](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/#limitations)). The gRPC get-started page says CDC currently only supports YSQL tables ([gRPC get started](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/)). YugabyteDB Anywhere CDC observability repeats that CDC replication slots are supported only for YSQL databases ([CDC observability](https://docs.yugabyte.com/stable/yugabyte-platform/alerts-monitoring/cdc-observability/)).

v2026.1.0 highlights mark **implicit publication** and **synchronize snapshots** GA, **DDL event streaming for CDC** EA, and **Flink CDC** TP ([v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/)). v2026.1.2 notes mark **gRPC streams via PostgreSQL syntax** EA.

### Output formats

Logical decoding plugins transform WAL changes into a client format. Callbacks run only when the transaction commits. YugabyteDB documents four plugins, all pre-packaged: `yboutput`, `pgoutput`, `test_decoding`, and `wal2json` ([Key concepts: output plugin](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#output-plugin)). `yboutput` is Yugabyte-specific and similar to `pgoutput`; replica identity `CHANGE` is not supported in `pgoutput`. All other listed plugins support `CHANGE`.

The YugabyteDB logical-replication connector accepts `plugin.name` values `yboutput` and `pgoutput`. The documented default on that property is `decoderbufs` ([connector properties](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector-properties/#plugin-name)). Flink CDC docs say YugabyteDB does not support the default `decoderbufs` plugin and require `pgoutput` ([Flink CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/#best-practices)).

The connector emits Debezium create/update/delete events, one Kafka topic per table by default, named `topicPrefix.schemaName.tableName` ([YugabyteDB connector](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#topic-names)). Optional transaction metadata topics record `BEGIN`/`END`. Kafka Connect converters determine the on-wire serialization of those records.

gRPC get-started documents Avro (with schema registry), JSON, and Protobuf converters for Kafka messages ([gRPC get started: serialization](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/#serialization)). The gRPC connector likewise writes Debezium events, one topic per table by default.

`pg_recvlogical` prints `test_decoding` text (`BEGIN`, row change, `COMMIT`) in the explore tutorial ([Explore CDC](https://docs.yugabyte.com/stable/explore/change-data-capture/#try-it-out)).

Replica identity controls before-image content. YugabyteDB supports `CHANGE` (default), `DEFAULT`, `FULL`, and `NOTHING`. PostgreSQL `INDEX` is not supported. For a given slot, the replica identity in force at slot creation is the one that applies ([Key concepts: replica identity](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#replica-identity)).

### Ordering

Logical replication: **per-slot ordered delivery**. Changes from transactions on all tables in the slot's publication are received in commit order, including across tablets ([logical replication guarantees](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#guarantees)). Architecture: each tablet sends changes in commit-time order; the virtual WAL assembles transactions and sends them to the walsender in transaction commit-time order ([CDC logical replication architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/cdc-logical-replication/#data-flow)).

Within a slot, LSN values are unique, comparable, and stable for the life of the slot. LSNs from different slots must not be compared. Yugabyte LSNs are not WAL byte offsets ([Key concepts: LSN](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#lsn)).

gRPC: **per-tablet ordered delivery**. Changes for one row, or rows in the same tablet, arrive in the order they occur. Order across tablets is not guaranteed ([gRPC architecture: guarantees](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/#cdc-guarantees)).

Flink CDC: default configurations do not guarantee cross-table consistency during end-to-end propagation ([Flink unsupported scenarios](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/#unsupported-scenarios)).

### At-least-once vs exactly-once

Logical replication overview: **at least once delivery**. Changes may be streamed again after a restart, for example if Kafka Connect writes to Kafka and crashes before committing the offset ([logical replication guarantees](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#guarantees)).

Key concepts, following PostgreSQL: a logical slot emits each change just once in normal operation. After interruption, if the checkpoint or start LSN falls in the middle of a transaction, **the entire transaction is retransmitted**. Logical decoding clients are responsible for avoiding ill effects from handling the same message more than once ([Key concepts: replication slot](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#replication-slot)). PostgreSQL 15 states the same client duty ([logical decoding concepts](https://www.postgresql.org/docs/15/logicaldecoding-explanation.html)).

The logical-replication connector page says that when the system is operating normally Debezium provides *exactly once* delivery, and that after a fault it provides *at least once* delivery. Consumers should always anticipate duplicates. Debezium changes are described as idempotent. Consumers can use LSN to detect duplicates ([connector: when things go wrong](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#behavior-when-things-go-wrong)).

gRPC architecture: **at-least-once delivery**. A tablet leader change can resend updates if the last pushed op id was not stored ([gRPC architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/#at-least-once-delivery)). The gRPC connector page uses the same Debezium wording: exactly-once when operating normally, at-least-once after a fault; consumers should anticipate duplicates ([gRPC connector: when things go wrong](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/debezium-connector-yugabytedb/#behavior-when-things-go-wrong)).

Flink CDC: the `postgres-cdc` source supports exactly-once, but end-to-end delivery depends on a transactional sink. Standard JDBC sinks provide at-least-once ([Flink unsupported scenarios](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/#unsupported-scenarios)).

The operational guarantee to design against is at-least-once plus idempotent consumers.

### Snapshot and backfill

A replication slot streams only transactions committed after the slot was created. A client that also needs earlier rows takes an **initial snapshot** with ordinary `SELECT`s, then streams from the slot. The snapshot is not part of the replication protocol. Slot creation establishes a **consistent point** (hybrid time): rows as of that point belong to the snapshot; later commits are streamed in commit order ([Key concepts: initial snapshot](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#initial-snapshot)).

From v2025.2.2, `CREATE_REPLICATION_SLOT` defaults to `EXPORT_SNAPSHOT` and returns an exported snapshot name for `SET TRANSACTION SNAPSHOT` in a `REPEATABLE READ` transaction. The alternative is `SET LOCAL yb_read_time` to the slot's hybrid time. Snapshot reads take no locks and do not block writes. Do not run DDL on tables being snapshotted between slot creation and the end of the snapshot.

The logical-replication connector `snapshot.mode` values are `initial` (default), `never`, and `initial_only` ([connector snapshots](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#snapshots)). The logical-replication snapshot is **not resumable**: a restart before completion starts the snapshot again from the first table, as of the same consistent point ([Key concepts](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#taking-the-snapshot)).

The gRPC connector `snapshot.mode` values are `never`, `initial`, and `initial_only`. With `initial`, an interrupted snapshot continues from that position; a completed snapshot for the stream ID resumes from server checkpoints ([gRPC connector snapshots](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/debezium-connector-yugabytedb/#snapshots)).

Flink CDC does not support incremental snapshots. `scan.incremental.snapshot.enabled` must stay false ([Flink CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/#unsupported-scenarios)).

A new slot after expiry or PITR rewind has a new consistent point, so the consumer must take a new snapshot ([Key concepts: slot unusable](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#when-a-slot-becomes-unusable), [logical replication PITR](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#cdc-with-point-in-time-recovery)).

## 2. PostgreSQL logical replication, logical decoding, and wal2json on YSQL

YugabyteDB states that logical replication uses [PostgreSQL Logical Replication](https://www.postgresql.org/docs/15/logical-replication.html) and a publish-subscribe model ([Key concepts](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/), [Explore CDC](https://docs.yugabyte.com/stable/explore/change-data-capture/)). Slot behavior is compared with **PostgreSQL 15** ([Slot behavior by version](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/slot-behavior-by-version/)). Explore CDC says YugabyteDB's `pg_recvlogical` is inherited from PostgreSQL 15.2 and should be used instead of a stock PostgreSQL binary.

YugabyteDB documents support for both PostgreSQL streaming replication protocols used for logical replication, with the same semantics: the Streaming Replication Protocol for all output plugins, and the Logical Streaming Replication Protocol for `pgoutput` and `yboutput`. **Physical replication is not supported** ([Key concepts: replication protocols](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#replication-protocols)). Those protocols are defined in [PostgreSQL 15 streaming replication](https://www.postgresql.org/docs/15/protocol-replication.html) and [logical streaming replication](https://www.postgresql.org/docs/15/protocol-logical-replication.html).

Documented PostgreSQL-compatible surface includes publications, `pg_create_logical_replication_slot`, `CREATE_REPLICATION_SLOT`, `START_REPLICATION`, `pg_replication_slots`, `pg_recvlogical`, and replication origins (origins marked EA; Yugabyte says the implementation mimics PostgreSQL and points at [replication origins](https://www.postgresql.org/docs/15/replication-origins.html)) ([Advanced topics: replication origins](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-topic/#replication-origins)).

`wal2json` is a documented output plugin, pre-packaged, and may stream without naming a publication (same as `test_decoding`). `pgoutput` and `yboutput` require `publication_names` ([Key concepts: slot scope](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#slot-scope)). Source at tag `v2026.1.3.3` vendors wal2json under `src/postgres/third-party-extensions/wal2json` and builds it from that tree's Makefile. The wal2json README in that tree describes JSON format version 1 (one object per transaction) and version 2 (one object per tuple). YugabyteDB docs do not add a separate wal2json option reference.

Source at the same tag loads plugin name `yboutput` by reusing `pgoutput`'s `_PG_output_plugin_init`, then enabling Yugabyte replica-identity `CHANGE` (`src/postgres/src/backend/replication/logical/logical.c`, `src/postgres/src/backend/replication/slot.c`, `src/postgres/src/backend/replication/pgoutput/pgoutput.c`).

Documented differences from PostgreSQL 15 that matter for a PostgreSQL CDC client ([Slot behavior by version](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/slot-behavior-by-version/), [logical replication limitations](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#limitations)):

- LSN is slot-scoped, not a WAL byte offset. `pg_current_wal_lsn`, `pg_wal_lsn_diff`, `IDENTIFY_SYSTEM`, and `txid_current` are unsupported. Functions that pull changes instead of server streaming are unsupported.
- A slot retains changes for **all tables in the database** from slot creation, not only published tables.
- A table not polled within 4 hours of slot creation becomes unqualified.
- Disconnected retention is time-limited (default 8 hours), then the slot expires. PostgreSQL retains WAL from `restart_lsn` without that time limit unless `max_slot_wal_keep_size` is set.
- `ALTER TABLE ... REPLICA IDENTITY` does not affect an existing slot.
- On v2026.1, rewrite DDL and `TRUNCATE` on non-colocated tables are allowed; the client does not receive a truncate record, and rewrite re-sends existing rows. Colocated rewrite/`TRUNCATE` remain blocked.
- Replica identity `INDEX` is unsupported. `pgoutput` does not support `CHANGE`.

The logical-replication connector default `plugin.name` of `decoderbufs` is not a documented Yugabyte plugin. Flink CDC states `decoderbufs` is unsupported. Source tag `v2026.1.3.3` has no `decoderbufs` path.

## 3. Transactional outbox and isolation

YugabyteDB documentation on the fetch date does not describe a transactional outbox, dual-write avoidance, or an outbox table pattern. The docs sitemap had no `outbox` URL. The only nearby first-party mention is a gRPC connector pointer to Debezium's outbox event router for Avro payload format, which is Debezium documentation, not a Yugabyte outbox design ([gRPC connector properties](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/debezium-connector-yugabytedb/)).

What Yugabyte does document, and what an application outbox would rest on:

- YSQL supports Serializable, Snapshot (SQL `REPEATABLE READ`), and Read Committed. New universes on v2025.2 or later enable Read Committed by default when deployed with yugabyted, YugabyteDB Anywhere, or Aeon. Otherwise Read Committed maps to Snapshot unless `yb_enable_read_committed_isolation` is true ([Isolation levels](https://docs.yugabyte.com/stable/explore/transactions/isolation-levels/)).
- `SELECT ... FOR UPDATE SKIP LOCKED` skips locked rows and is documented as useful for multiple consumers of a **queue-like table** ([Explicit locking](https://docs.yugabyte.com/stable/explore/transactions/explicit-locking/#skip-locked-clause)). `SKIP LOCKED` is **not supported in Serializable** isolation ([Concurrency control](https://docs.yugabyte.com/stable/architecture/transactions/concurrency-control/#skip-locked-clause), issue [#5683](https://github.com/yugabyte/yugabyte-db/issues/5683)).
- CDC emits a change only when the transaction commits ([Key concepts: output plugin](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#output-plugin)).

Implication, not a Yugabyte outbox specification: a YSQL transaction can commit domain rows and an outbox row together, which is the usual way to avoid an uncoordinated dual write. CDC can then capture the outbox table, or the domain tables. Isolation still matters for an outbox poller that uses `SKIP LOCKED`: that poller cannot run at Serializable. CDC consumers do not take those row locks; they read the committed change stream.

CDC and an outbox answer different questions. CDC reports row-level `INSERT`/`UPDATE`/`DELETE` (plus snapshot `READ`s). An outbox row can carry a domain event the application chose to record. Yugabyte CDC docs do not say that row-level events are a substitute for a domain event log.

## 4. Streaming to Kafka, connectors, and custom consumers

Documented Kafka path for logical replication: create publications, deploy the YugabyteDB Connector on Kafka Connect, consume the slot, publish to Kafka ([CDC landing](https://docs.yugabyte.com/stable/additional-features/change-data-capture/), [Explore CDC](https://docs.yugabyte.com/stable/explore/change-data-capture/#how-it-works)). The connector class is `io.debezium.connector.postgresql.YugabyteDBConnector`. JARs are published separately from the database ([logical replication connector releases](https://docs.yugabyte.com/stable/releases/cdc-connector/logical-replication/)). Latest listed logical-replication connector on the fetch date: `dz.2.5.2.yb.2026.1.3.0.1` (19 November 2026). Connector docs say to use the latest stable connector, which supports its YugabyteDB series and earlier series, not later series ([connector compatibility](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#connector-compatibility)).

gRPC path: create a stream (`yb_grpc` slot on v2026.1.2.0+, or legacy `yb-admin create_change_data_stream`), deploy `io.debezium.connector.yugabytedb.YugabyteDBgRPCConnector` ([gRPC get started](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/), [Debezium integration](https://docs.yugabyte.com/stable/integrations/cdc/debezium/)). Latest listed gRPC connector: `dz.1.9.5.yb.grpc.2026.1.2.0.3`. Kafka Connect 4.x support is EA and currently applies only to the gRPC connector from `dz.1.9.5.yb.grpc.2026.1.2.0.2`.

Tutorials cover Amazon MSK, Azure Event Hubs, Confluent Cloud, and Redpanda ([Kafka environments](https://docs.yugabyte.com/stable/develop/tutorials/cdc-tutorials/)). Best practices: fan-out to many applications should use one slot into Kafka, then many Kafka consumers ([Best practices: fan out](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/best-practices/#fan-out)). Do not reuse Kafka topics across slots: LSNs are not comparable across slots, and leftover Connect offsets can skip records ([Best practices: Kafka topics](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/best-practices/#avoid-reusing-kafka-topics-across-slots)).

Custom consumers are documented without Kafka: `pg_recvlogical` against a `test_decoding` slot ([Explore CDC](https://docs.yugabyte.com/stable/explore/change-data-capture/#try-it-out)). The same slot/plugin surface includes `wal2json` and `pgoutput`. gRPC architecture documents `getChangesCDCSDK` as the native poll API ([gRPC architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/)). YugabyteDB docs do not provide a first-party non-Java client for that RPC.

Flink CDC is a TP pipeline: logical slot with `pgoutput`, Flink `postgres-cdc`, then a Flink sink ([Flink CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/)).

The gRPC protocol index links Yugabyte blog posts, including Debezium Server. Those posts are secondary and are not used as evidence here. Official docs describe Kafka Connect deployment of the Yugabyte connectors.

## 5. Guarantees for projection updates

**Idempotency.** Required. Logical replication and gRPC CDC are at-least-once. Retransmitted transactions keep the same LSNs for a given slot, so a consumer can skip duplicates by LSN ([Key concepts: LSN determinism](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#lsn), [disconnection](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#disconnection-and-reconnection)). Connector upgrade and re-snapshot docs tell sinks to apply events idempotently, for example upsert on the primary key ([Upgrade the connector](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/upgrade-connector/#when-a-re-snapshot-is-required)). After a table rewrite on v2026.1, existing rows are streamed again; consumers must tolerate rows they have already received ([Advanced topics: rewrite](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-topic/#what-the-client-receives)).

**Stale or out-of-order events.** Logical replication: no gaps. Receiving a change with commit time *t* implies all transactions with commit time lower than *t* have already been received, and all older changes for that row have been received ([logical replication guarantees](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#guarantees)). That is commit-order delivery on one slot, not a promise that a slow projection is current. gRPC CDC can deliver a later update from another tablet before an earlier update ([gRPC architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/#per-tablet-ordered-delivery)). `TRUNCATE` on v2026.1 sends no truncate record, so a later insert that reuses a primary key can arrive as an insert of a key the consumer already holds ([Advanced topics](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-topic/#what-the-client-receives), issue [#29674](https://github.com/yugabyte/yugabyte-db/issues/29674)).

**Checkpointing.** Logical replication: the consumer acknowledges LSNs; the slot restart time advances to the latest fully acknowledged commit. Slot state lives in `cdc_state` with a per-tablet checkpoint and survives reconnects and node failure ([Key concepts: restart time](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#restart-time)). The connector stores LSN offsets in Kafka Connect. gRPC: a checkpoint per stream ID and tablet is updated after a successful Kafka write; EXPLICIT checkpointing is the documented connector mode ([gRPC architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/), [gRPC connector prerequisites](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/debezium-connector-yugabytedb/#prerequisites)). Never drop a slot or stream that a consumer still needs.

**HYBRID_TIME LSN.** All records of a transaction share the commit record's LSN. Acknowledge only a `COMMIT` LSN, after applying the whole transaction ([Key concepts: LSN type](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/key-concepts/#lsn-type)).

**Reconstructible projections.** Snapshot plus stream can rebuild a projection from current table state and later commits, provided the snapshot finishes inside the retention and "of interest" windows. After slot expiry, history needed for the old stream is gone; rebuild requires a new slot and a new snapshot of current tables. Intermediate history that was never snapshotted and is no longer in retained WAL cannot be replayed from CDC.

## 6. Operational prerequisites

**Replication slots (logical replication and Flink).** Create a logical slot; optionally a publication. Slot names are unique across databases ([CREATE_REPLICATION_SLOT](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/streaming_create_repl_slot/)). The CDC user is a PostgreSQL replication client and needs `REPLICATION` and `LOGIN`. Replication connections may need `ysql_hba.conf` entries ([connector setup](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#setting-up-yugabytedb)). A slot should have at most one consumer; Yugabyte does not lock the slot to one consumer (issue [#20755](https://github.com/yugabyte/yugabyte-db/issues/20755)). Start streaming within 4 hours of slot creation. Default expiry is 8 hours without a poll.

**CDC service.** Logical replication architecture: CDC service reads tablet WAL from a checkpoint; virtual WAL assembles transactions; walsender streams to the client. With implicit publication (default on v2026.1), the CDC service runs on YB-TServer and YB-Master ([logical replication architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/cdc-logical-replication/#architecture)). gRPC architecture: every YB-TServer has a stateless CDC service with `createCDCSDKStream` and `getChangesCDCSDK` ([gRPC architecture](https://docs.yugabyte.com/stable/architecture/docdb-replication/change-data-capture/#architecture)).

**gRPC network.** The gRPC connector needs YB-Master and YB-TServer ports open; documented defaults are **7100** and **9100** ([gRPC get started](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/#set-up-yugabytedb-for-cdc)). Logical replication uses the YSQL port (docs and connector default **5433**).

**Kafka Connect** for the official connectors: ZooKeeper is still shown in the logical-replication get-started tutorial; Kafka and Kafka Connect are required. Connector JARs are separate downloads.

**Retention flags.** `cdc_intent_retention_ms` and `cdc_wal_retention_time_secs` default to 8 hours and must stay consistent. From v2024.2.1, documented maximum retention is 24 hours ([Advanced configuration](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-configuration/#retention-of-resources), [gRPC retain data](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/#retain-data-for-longer-durations)). `FULL`/`DEFAULT` replica identity holds compaction barriers until the client acknowledges, which can degrade reads if CDC lags.

**DDL.** Do not enable transactional DDL (`ysql_yb_ddl_transaction_block_enabled`) while using CDC. Do not run DDL between slot creation and the end of snapshot consumption of the last table.

**Local Compose (not a Yugabyte source).** Presence publishes YSQL 5433 and does not publish 7100/9100. A later logical-replication consumer can reach YSQL on 5433. A later gRPC connector would need the master/tserver RPC ports as well.

**Kubernetes.** The Kubernetes deploy index and best-practices page do not document CDC, replication slots, Kafka Connect, or CDC retention on Kubernetes ([Deploy on Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/), [Kubernetes best practices](https://docs.yugabyte.com/stable/deploy/kubernetes/best-practices/)). CDC docs are deployment-agnostic: slots, YSQL or RPC connectivity, retention, and Kafka Connect. YugabyteDB Anywhere documents CDC slot monitoring for YSQL. Aeon documents managed CDC with a default of two active slots; that is a cloud product limit, not the local Compose limit.

## 7. Not supported, preview, or beta on current docs

Maturity marks on the fetched v2026.1 docs:

| Item | Mark / status | Source |
| --- | --- | --- |
| PostgreSQL replication protocol CDC | EA | [CDC landing](https://docs.yugabyte.com/stable/additional-features/change-data-capture/) |
| gRPC replication protocol CDC | EA | same |
| Manage gRPC streams with PostgreSQL slot syntax (v2026.1.2.0+) | EA | [gRPC get started](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/cdc-get-started/), [v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) |
| Replication origins | EA | [Advanced topics](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/advanced-topic/#replication-origins) |
| DDL event streaming for CDC (v2026.1) | EA | [v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) |
| Intra-transactional before image flag | EA; default false | [YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/yb-tserver/#cdc-enable-intra-transactional-before-image) |
| Kafka Connect 4.x for the gRPC connector | EA | [v2026.1.2 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) |
| Apache Flink CDC | TP | [CDC landing](https://docs.yugabyte.com/stable/additional-features/change-data-capture/), [Flink CDC](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-flink-cdc/) |
| Parallel streaming of one table | TP | [connector parallel streaming](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/yugabytedb-connector/#parallel-streaming) |
| Transactional CDC streams via `yb-admin` `USE_SNAPSHOT` | TP | [yb-admin](https://docs.yugabyte.com/stable/admin/yb-admin/#creating-a-stream-for-transactional-cdc) |
| Cluster-wide `gv$pg_stat_replication` | TP | [Monitor](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/monitor/#pg-stat-replication) |
| Implicit publication (v2026.1 default) | GA | [v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) |
| Synchronize snapshots / `pg_export_snapshot` | GA | same |

Documented as unsupported or limited on current logical-replication docs ([limitations](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/#limitations), [slot behavior](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-logical-replication/slot-behavior-by-version/)):

- YCQL tables
- Physical replication
- CDC on tables that are the **target** of xCluster (source tables may use both)
- CDC on read replicas (issue [#11116](https://github.com/yugabyte/yugabyte-db/issues/11116))
- Transactional DDL with CDC
- Replica identity `INDEX`
- Replica identity `CHANGE` with `pgoutput`
- Cross-slot LSN comparison and LSN arithmetic that assumes byte offsets
- `decoderbufs` (Flink docs; not in the four-plugin list)
- Incremental snapshots (Flink)
- Truncate records to the client; rewrite re-sends rows
- Rewrite/`TRUNCATE` on colocated tables while logical replication is active
- Multiple concurrent consumers of one slot (unenforced; unsafe)
- Savepoints before v2025.2.2.0

gRPC-only limitations also include: one namespace per stream; primary key required; no schema evolution for rewrite DDL, `DROP TABLE`, or `TRUNCATE`; composite types unsupported ([gRPC limitations](https://docs.yugabyte.com/stable/additional-features/change-data-capture/using-yugabytedb-grpc-replication/#limitations)). gRPC connector docs still say monitored tables should have a primary key. Logical replication enabled streaming of tables without primary keys by default in the v2026.1 changelog (issue [#29423](https://github.com/yugabyte/yugabyte-db/issues/29423)); the logical-replication connector still asks for `message.key.columns` when a table has no primary key.

v2026.1.3.3 itself lists no YugabyteDB changes ([v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/#v2026.1.3.3---december-16-2026)).

## Whether the mechanism choice can wait

Primary sources do not discuss Presence, BaseX, or a delayed CDC rollout. From the documented CDC rules:

- A slot or stream captures commits **after** it is created. Creating CDC later does not recover earlier WAL.
- Current table state can still be read later with a snapshot, including a CDC initial snapshot, and projections can be rebuilt from that committed YSQL state.
- An application outbox written in the same commit as the domain change would retain a durable event record independent of CDC WAL retention. Yugabyte does not document that pattern; it documents the transaction and `SKIP LOCKED` pieces.
- CDC remains EA, with operational duties (slots, retention, idempotent consumers, no transactional DDL). That work can wait until a projection consumer exists, provided the write path already commits the source of truth in Yugabyte and does not dual-write to a projection store.

## Unknown because primary sources were silent

- Any Yugabyte-recommended transactional outbox schema, poller, or comparison with CDC.
- Kubernetes-specific CDC deployment, storage, or Kafka Connect guidance.
- A first-party non-Kafka, non-Java client for gRPC `getChangesCDCSDK`.
- Whether the logical-replication connector property default `decoderbufs` is a documentation leftover; Flink docs say `decoderbufs` is unsupported, and the v2026.1.3.3 source tree has no `decoderbufs` plugin.
- End-to-end exactly-once from Yugabyte commit to an arbitrary projection store. Docs give at-least-once CDC and, for Flink, sink-dependent end-to-end delivery.
- How CDC interacts with YSQL isolation levels. CDC docs describe commit-time streaming and do not mention isolation.
- Official wal2json option defaults as Yugabyte ships them, beyond plugin presence and the vendored README.
- Whether Presence's `yugabyted` process needs extra flags before `CREATE PUBLICATION` / slot creation. Self-managed logical-replication docs describe SQL setup and connector privileges; they do not list a yugabyted CDC enable flag. Aeon says new clusters on v2024.1.1+ have CDC available automatically.
- BaseX as a CDC sink. Yugabyte docs do not mention BaseX.
