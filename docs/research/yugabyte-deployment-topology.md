# YugabyteDB Kubernetes topology and the path from a single-node YSQL universe

Presence Compose currently runs one `yugabyted` container, image `yugabytedb/yugabyte:2026.1.3.3-b3`, YSQL on host port 5433, and database `presence`. The parent Compose stack also runs fedblog BaseX separately. Architecture direction wants Presence to ride a common Yugabyte backbone while remaining an independent application, graduating from shared resources to dedicated resources without application redesign.

This note records what YugabyteDB v2026.1 documents for Kubernetes and multi-node topology, and which of those choices stay an infrastructure concern later. It reports product capabilities only. It does not invent Holarchy policy.

Related note: [`yugabyte-partitioning-and-placement.md`](yugabyte-partitioning-and-placement.md) covers SQL partitions, tablets, tablespaces, and geo-partitioning as placement layers.

## Fetch

Fetched on 23 December 2026. Official docs at `https://docs.yugabyte.com/stable/` identify themselves as **v2026.1 STS**. Versioned `/v2026.1/` returned 404. Page dates below are HTML `dateModified` values from the fetched pages. HTTP responses did not include `Last-Modified`.

The Presence image tag matches the Helm chart’s documented app version: chart `2026.1.3`, app `2026.1.3.3-b3`. Release notes date that build **16 December 2026**.

| Source | Revision / date | Status |
| --- | --- | --- |
| [Release versioning](https://docs.yugabyte.com/stable/releases/versioning/) | v2026.1 STS; page dateModified 19 December 2025 | Version policy. First release of the year is STS |
| [What's new in v2026.1](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) | v2026.1.3.3, 16 December 2026, build `2026.1.3.3-b3`; page dateModified 16 December 2026 | Matches Presence image |
| [Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/) | v2026.1 STS; 26 November 2026 | Universe, RF, namespace, YSQL, xCluster |
| [YB-Master](https://docs.yugabyte.com/stable/architecture/yb-master/) | v2026.1 STS; 10 December 2026 | Catalog, DDL, balancing; not on I/O path |
| [YB-TServer](https://docs.yugabyte.com/stable/architecture/yb-tserver/) | v2026.1 STS; 29 October 2026 | Tablets and user I/O |
| [Synchronous replication](https://docs.yugabyte.com/stable/architecture/docdb-replication/replication/) | v2026.1 STS; 29 October 2026 | RF vs fault tolerance table |
| [Query layer](https://docs.yugabyte.com/stable/architecture/query-layer/) | v2026.1 STS; 25 November 2025 | YSQL default port 5433 |
| [YSQL API](https://docs.yugabyte.com/stable/api/ysql/) | v2026.1 STS; 14 November 2025 | PostgreSQL 15 query layer |
| [ysqlsh](https://docs.yugabyte.com/stable/api/ysqlsh/) | v2026.1 STS; 25 September 2026 | Default port 5433 |
| [Default ports](https://docs.yugabyte.com/stable/reference/configuration/default-ports/) | v2026.1 STS; 16 January 2026 | 5433 YSQL, 7000/9000 UIs |
| [Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/) | v2026.1 STS; 29 October 2026 | Production RF, master/TServer counts |
| [Deploy on Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/) | v2026.1 STS; 7 May 2026 | Single-zone, multi-zone, multi-cluster |
| [Open source Kubernetes (Helm)](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/helm-chart/) | v2026.1 STS; 22 September 2026 | Chart 2026.1.3 / app 2026.1.3.3-b3; scale TServers |
| [Open source Kubernetes Operator](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/yugabyte-operator/) | v2026.1 STS; 25 November 2025 | Stub page; points at GitHub |
| [Connect clients to Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/clients/) | v2026.1 STS; 14 November 2025 | `yb-tservers` Service, port 5433 |
| [Kubernetes best practices](https://docs.yugabyte.com/stable/deploy/kubernetes/best-practices/) | v2026.1 STS; 23 January 2025 | Local vs remote SSD |
| [Multi-zone Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/multi-zone/) | v2026.1 STS; 18 March 2026 | 3-zone Helm |
| [Multi-cluster Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/multi-cluster/) | v2026.1 STS; 18 March 2026 | 3-region GKE |
| [Helm chart `values.yaml`](https://raw.githubusercontent.com/yugabyte/charts/master/stable/yugabyte/values.yaml) | Chart defaults fetched 23 December 2026 | `replicas.master: 3`, `replicas.tserver: 3`; `ybc.enabled: false` |
| [Docker quick start](https://docs.yugabyte.com/stable/quick-start/docker/) | v2026.1 STS; 27 July 2026 | Local RF 1; image `2026.1.3.3-b3` |
| [Kubernetes quick start](https://docs.yugabyte.com/stable/quick-start/kubernetes/) | v2026.1 STS; 30 June 2026 | Local Minikube is development |
| [yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/) | v2026.1 STS; 2 December 2026 | Join, RF, backup/restore, Docker multi-node |
| [Start yugabyted](https://docs.yugabyte.com/stable/deploy/manual-deployment/start-yugabyted/) | v2026.1 STS; 9 April 2026 | Single-region multi-zone with yugabyted |
| [Run the examples](https://docs.yugabyte.com/stable/explore/cluster-setup-local/) | v2026.1 STS; 3 December 2026 | RF 1 single-node; RF 3 when third node joins |
| [YugabyteDB Anywhere](https://docs.yugabyte.com/stable/yugabyte-platform/) | v2026.1 STS; 22 September 2026 | Self-managed DBaaS |
| [Plan your universe](https://docs.yugabyte.com/stable/yugabyte-platform/create-deployments/create-universes-overview/) | v2026.1 STS; 5 November 2026 | Production minimum 3 nodes; RF 1 option |
| [Scale universes](https://docs.yugabyte.com/stable/yugabyte-platform/scale-deployments/edit-universe/) | v2026.1 STS; 26 October 2026 | Increase RF; operator cannot change RF |
| [YBA Kubernetes provider](https://docs.yugabyte.com/stable/yugabyte-platform/configure-yugabyte-platform/kubernetes/) | v2026.1 STS; 16 November 2026 | YBA uses Helm chart defaults |
| [YBA Kubernetes Operator](https://docs.yugabyte.com/stable/yugabyte-platform/anywhere-automation/yb-kubernetes-operator/) | v2026.1 STS; 11 November 2026 | `replicationFactor` immutable after create |
| [Multi-region deployments](https://docs.yugabyte.com/stable/explore/multi-region-deployments/) | v2026.1 STS; 14 January 2026 | Four geo models |
| [Synchronous multi region](https://docs.yugabyte.com/stable/explore/multi-region-deployments/synchronous-replication-ysql/) | v2026.1 STS; 22 September 2026 | RF 3 across 3 regions |
| [Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/) | v2026.1 STS; 6 October 2026 | LIST partitions + tablespaces |
| [Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/) | v2026.1 STS; 9 October 2026 | Replica placement |
| [Multi-DC deployment](https://docs.yugabyte.com/stable/deploy/multi-dc/) | v2026.1 STS; 23 July 2025 | Stretch vs xCluster |
| [Horizontal scalability](https://docs.yugabyte.com/stable/explore/linear-scalability/) | v2026.1 STS; 25 November 2025 | Add nodes without app disruption |
| [Scale out by adding nodes](https://docs.yugabyte.com/stable/explore/linear-scalability/node-addition/) | v2026.1 STS; 10 December 2025 | Rebalance tablets onto new TServers |
| [Cluster balancing](https://docs.yugabyte.com/stable/architecture/docdb-sharding/cluster-balancing/) | v2026.1 STS; 10 December 2025 | Scale-out rebalance |
| [Backup and restore](https://docs.yugabyte.com/stable/manage/backup-restore/) | v2026.1 STS; 13 September 2026 | Snapshots, PITR |
| [Distributed snapshots](https://docs.yugabyte.com/stable/manage/backup-restore/snapshot-ysql/) | v2026.1 STS; 13 September 2026 | Per-database; in-place restore limits; export/import |
| [Export and import](https://docs.yugabyte.com/stable/manage/backup-restore/export-import-data-ysql/) | v2026.1 STS; 25 September 2026 | `ysql_dump` / `ysql_dumpall` |
| [ysql_dump](https://docs.yugabyte.com/stable/admin/ysql-dump/) | v2026.1 STS; 23 October 2026 | Reconstruct on other machines |
| [Point-in-time recovery](https://docs.yugabyte.com/stable/manage/backup-restore/point-in-time-recovery/) | v2026.1 STS; 13 September 2026 | Inspect, clone, rewind, restore |
| [Migrate data](https://docs.yugabyte.com/stable/manage/data-migration/) | v2026.1 STS; 17 November 2026 | Voyager is for other databases into Yugabyte |
| [YBA restore universe data](https://docs.yugabyte.com/stable/yugabyte-platform/back-up-restore-universes/restore-universe-data/) | v2026.1 STS; 13 September 2026 | Restore to a target universe |
| [CREATE DATABASE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_database/) | v2026.1 STS; 13 September 2026 | Connection limit, colocation |
| [CREATE SCHEMA](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_schema/) | v2026.1 STS; 2 September 2026 | Schema is a namespace inside a database |
| [Databases, schemas, and tables](https://docs.yugabyte.com/stable/explore/ysql-language-features/databases-schemas-tables/) | v2026.1 STS; 29 October 2026 | Multiple isolated databases; `public` schema |
| [SQL feature support](https://docs.yugabyte.com/stable/api/ysql/sql-feature-support/) | v2026.1 STS; 21 November 2026 | SERIAL, schemas, roles |
| [RBAC overview](https://docs.yugabyte.com/stable/secure/authorization/rbac-model/) | v2026.1 STS; 13 January 2026 | Roles, users, default superusers |
| [Grant privileges](https://docs.yugabyte.com/stable/secure/authorization/ysql-grant-permissions/) | v2026.1 STS; 23 July 2025 | Schema USAGE, table privileges |
| [Rate limiting connections](https://docs.yugabyte.com/stable/develop/quality-of-service/limiting-connections/) | v2026.1 STS; 14 November 2025 | Tenant mapped to database + user |
| [PostgreSQL client drivers](https://docs.yugabyte.com/stable/develop/drivers-orms/ysql-client-drivers/) | v2026.1 STS; 2 March 2026 | libpq and PostgreSQL 15 |
| [Rust drivers and ORMs](https://docs.yugabyte.com/stable/develop/drivers-orms/rust/) | v2026.1 STS; 14 July 2026 | Diesel vs Rust smart driver |
| [Diesel ORM](https://docs.yugabyte.com/stable/develop/drivers-orms/rust/diesel/) | v2026.1 STS; 14 November 2025 | Example uses Diesel 1.4.4 and port 5433 |
| [Drivers and ORMs index](https://docs.yugabyte.com/stable/develop/drivers-orms/) | v2026.1 STS; 25 November 2025 | Lists Diesel; no SeaORM or sqlx row |
| [Smart drivers](https://docs.yugabyte.com/stable/develop/drivers-orms/smart-drivers/) | v2026.1 STS; 22 September 2026 | Cluster-aware load balancing |
| [YSQL client best practices](https://docs.yugabyte.com/stable/develop/best-practices-develop/clients/) | v2026.1 STS; 13 August 2026 | Single connection for DDL sequences |
| [YSQL Connection Manager setup](https://docs.yugabyte.com/stable/additional-features/connection-manager-ysql/ycm-setup/) | v2026.1 STS; 24 November 2026 | Client port stays 5433 when enabled |
| [Transactional DDL](https://docs.yugabyte.com/stable/architecture/transactions/transactional-ddl/) | v2026.1 STS; 29 September 2026 | Disabled by default |
| [Isolation levels](https://docs.yugabyte.com/stable/architecture/transactions/isolation-levels/) | v2026.1 STS; 10 December 2025 | Read Committed default on yugabyted |
| [Enhanced PostgreSQL compatibility](https://docs.yugabyte.com/stable/reference/configuration/postgresql-compatibility/) | v2026.1 STS; 7 May 2026 | EPCM defaults on yugabyted |
| Presence [`compose.yaml`](../../compose.yaml) | Working tree, 23 December 2026 | Local context only. One `yugabyted`, database `presence` |
| Presence [`Cargo.toml`](../../Cargo.toml) | Working tree, 23 December 2026 | Local context only. Diesel 1.4.5 |

## Short answer

1. **Kubernetes topology.** A universe is one primary cluster of YB-Master and YB-TServer processes, plus optional read-replica clusters. Helm’s default is 3 master pods and 3 TServer pods. YSQL clients talk to TServers on port 5433. YugabyteDB Anywhere deploys the same Helm chart. `yugabyted` is a separate launcher for laptops and VMs.
2. **Production vs local.** Local single-host `yugabyted` is documented as development. Production wants RF at least 3, as many masters as RF, and at least as many TServers as RF. RF 1 has fault tolerance 0.
3. **Independent TServer scale.** In an RF 3 cluster, only TServers need to grow; master count stays at RF. Adding TServers rebalances tablets. Application replica count is a separate client concern.
4. **Geo models.** Documented models are synchronous stretch, geo-partitioning with tablespaces, xCluster async replication between universes, and read replicas. Kubernetes documents single-zone, multi-zone, and multi-cluster.
5. **Backup and migration.** Snapshots are per YSQL database. `ysql_dump` reconstructs a database on another machine. YBA can restore a backup onto a target universe. Docs do not describe converting a Compose RF 1 volume in place into a Kubernetes RF 3 universe.
6. **YSQL surface Presence uses.** YSQL is PostgreSQL 15 wire-compatible on port 5433. `CREATE DATABASE` and standard SQL clients work. Diesel is documented; Diesel is incompatible with the Rust smart driver. Migration DDL should use a single connection.
7. **Isolation.** A YSQL namespace is a database. Schemas live inside a database. Roles and grants control access. Connection limits can be set per database. Docs do not define a “shared universe vs dedicated universe” product policy.
8. **Lock-in.** Node count, RF, zones, Helm vs YBA vs `yugabyted`, and backup tooling can stay infrastructure. Database name, schema, roles, connection URL, Diesel, and any later geo-partition keys are application choices.

## 1. Documented Kubernetes topology

A YugabyteDB **universe** “comprises one primary cluster and zero or more read replica clusters.” A cluster is a group of nodes. The terms *cluster* and *universe* are sometimes used interchangeably, but a universe can contain more than one cluster. ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/))

Two services make up a cluster ([Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/)):

- **YB-Master** keeps system metadata (namespaces, tables, tablet locations, roles), coordinates DDL, and runs cluster balancing. Masters form a Raft group. The master is “not in the critical path of normal I/O operations.” Master peer count is the universe replication factor. ([YB-Master](https://docs.yugabyte.com/stable/architecture/yb-master/), [Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/))
- **YB-TServer** handles user I/O. Table data is split into tablets. Each tablet has as many peers as the replication factor, hosted on different TServers. ([YB-TServer](https://docs.yugabyte.com/stable/architecture/yb-tserver/), [Synchronous replication](https://docs.yugabyte.com/stable/architecture/docdb-replication/replication/))

**Replication factor (RF)** is the number of copies of data. Fault tolerance `k` needs RF `2k + 1`. RF 1 or 2 has FT 0. RF 3 or 4 has FT 1. RF 5 or 6 has FT 2. “The RF should be an odd number to ensure majority consensus can be established during failures.” Default RF is 3. You need at least as many nodes as the RF. Master count should match RF. TServer count should not be less than RF. ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/), [Synchronous replication](https://docs.yugabyte.com/stable/architecture/docdb-replication/replication/), [Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/))

Kubernetes deploy docs list three topologies ([Deploy on Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/)):

- Single-zone, on OSS Kubernetes, EKS, GKE, and AKS.
- Multi-zone, on EKS and GKE: a 3-zone universe on a 3-zone Kubernetes cluster, using the standard single-zone Helm chart to place one third of the nodes in each zone. ([Multi-zone Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/multi-zone/))
- Multi-cluster: a three-region universe on three GKE clusters, again using the single-zone Helm chart. ([Multi-cluster Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/multi-cluster/))

**Helm.** The OSS Helm page documents chart `yugabytedb/yugabyte` version `2026.1.3` with app version `2026.1.3.3-b3`. Default values shown on that page are `replicas.master: 3` and `replicas.tserver: 3`. After install, pods are `yb-master-0..2` and `yb-tserver-0..2`. External clients use `yb-tserver-service` on port 5433. ([Open source Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/helm-chart/)) The chart `values.yaml` fetched the same day uses image tag `2026.1.3.3-b3`, `replicas.master: 3`, `replicas.tserver: 3`, `totalMasters: 3`, and `ybc.enabled: false`. ([Helm values.yaml](https://raw.githubusercontent.com/yugabyte/charts/master/stable/yugabyte/values.yaml))

**OSS Kubernetes Operator.** The OSS operator page is a short pointer to the GitHub project. It does not document replica counts, RF, or YSQL ports. ([Open source Kubernetes Operator](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/yugabyte-operator/))

**YugabyteDB Anywhere.** YBA is a self-managed database-as-a-service that deploys universes on-prem, public cloud, and Kubernetes. ([YugabyteDB Anywhere](https://docs.yugabyte.com/stable/yugabyte-platform/)) A Kubernetes provider uses Helm chart defaults unless overridden. ([YBA Kubernetes provider](https://docs.yugabyte.com/stable/yugabyte-platform/configure-yugabyte-platform/kubernetes/)) A separate YBA Kubernetes Operator manages universes as a `ybuniverse` CRD. ([YBA Kubernetes Operator](https://docs.yugabyte.com/stable/yugabyte-platform/anywhere-automation/yb-kubernetes-operator/))

**yugabyted.** `yugabyted` launches universes “locally on your laptop, or on VMs for production deployments.” Each node still runs YB-Master and YB-TServer. Additional nodes join with `--join`. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/)) Helm Kubernetes installs do not use `yugabyted`; they run master and TServer StatefulSets.

Presence Compose matches the Docker quick start: one container, `bin/yugabyted start`, RF 1, ports 5433 / 15433 / 7000 / 9000. ([Docker quick start](https://docs.yugabyte.com/stable/quick-start/docker/), Presence `compose.yaml`)

## 2. Minimum production topology vs local/dev single-node

Quick-start pages for Linux, Docker, and Kubernetes say: “The local cluster setup on a single host is intended for development and learning. For production deployment, performance benchmarking, or deploying a true multi-node on multi-host setup, see Deploy YugabyteDB.” ([Docker quick start](https://docs.yugabyte.com/stable/quick-start/docker/), [Kubernetes quick start](https://docs.yugabyte.com/stable/quick-start/kubernetes/), [Linux quick start](https://docs.yugabyte.com/stable/quick-start/linux/))

The Docker quick start creates “a 1-node cluster with a replication factor (RF) of 1” using image `yugabytedb/yugabyte:2026.1.3.3-b3`. Status output shows `Replication Factor : 1`. ([Docker quick start](https://docs.yugabyte.com/stable/quick-start/docker/)) Explore setup repeats the RF 1 single-node command. ([Run the examples](https://docs.yugabyte.com/stable/explore/cluster-setup-local/))

Production checklist:

- Default RF is 3.
- At least as many nodes as RF: one node for RF 1, three nodes for RF 3.
- Master count should match RF, each on a separate machine.
- TServer count should not be less than RF, each on a separate machine.
- Prefer odd RF. ([Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/))

YBA planning: “For most production applications, at least 3 nodes with 4 to 8 vCPUs per node.” “For the universe to be resilient, you need a minimum of 3 nodes.” RF 1 is allowed in Expert mode and as a Single-Node Cluster option; “RF 1 is not resilient to outages.” “Single-node and RF 1 universes are too limited for staging.” ([Plan your universe](https://docs.yugabyte.com/stable/yugabyte-platform/create-deployments/create-universes-overview/))

Helm’s tested default is a 3-node Kubernetes cluster. Minikube is documented as a resource-constrained local install that still uses the chart defaults for replica counts, with reduced CPU and memory requests. ([Open source Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/helm-chart/))

`yugabyted` itself is documented for production on VMs. That is a different claim from the single-host RF 1 quick start. A production `yugabyted` universe is a multi-node join, not one Compose container. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))

Hardware floor on the checklist is 2 cores and 2 GB RAM. Production YSQL is listed as 16+ cores and 64 GB+ RAM. Those figures are per the checklist’s production requirement, not a Kubernetes-specific minimum. ([Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/))

## 3. Scaling tablet servers independently of application instances

YugabyteDB “can start small and add nodes as needed.” Scaling is “completely transparent to the applications.” Horizontal scaling adds nodes; tablets rebalance onto them. ([Horizontal scalability](https://docs.yugabyte.com/stable/explore/linear-scalability/))

When a node is added to an RF 3 cluster, a new tablet replica bootstraps on the new node, then leadership can move so leaders stay even. Throughput is not affected during asynchronous bootstrap. ([Scale out by adding nodes](https://docs.yugabyte.com/stable/explore/linear-scalability/node-addition/)) The cluster balancer “will gracefully move tablet data and leaders to the new nodes, without any application impact.” ([Cluster balancing](https://docs.yugabyte.com/stable/architecture/docdb-sharding/cluster-balancing/))

On Helm, TServer replica count is a chart value:

```sh
helm upgrade --set replicas.tserver=5 yb-demo ./yugabyte
```

“Note that only the YB-TServers need to be scaled in a replication factor 3 cluster, which keeps the masters count at 3.” ([Open source Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/helm-chart/))

YBA horizontal scaling adds nodes or pods. Increasing RF requires at least as many nodes as the new RF. RF cannot be decreased. On Kubernetes, YBA adds master pods until master count matches the new RF. ([Scale universes](https://docs.yugabyte.com/stable/yugabyte-platform/scale-deployments/edit-universe/))

Application instances are clients. They connect to TServers. Inside Kubernetes, apps should use `yb-tservers.<namespace>.svc.cluster.local`, which has one A record per TServer pod. ([Connect clients to Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/clients/)) After a cluster expands, “newly added nodes do not automatically start to receive client traffic.” The application or pooler must open new connections or recycle them. ([YSQL client best practices](https://docs.yugabyte.com/stable/develop/best-practices-develop/clients/))

Docs do not couple Presence (or any application) replica count to TServer count. TServers hold tablets. Application processes hold connections.

## 4. Multi-region / geo deployment models

YugabyteDB documents four predominant multi-region topologies ([Multi-region deployments](https://docs.yugabyte.com/stable/explore/multi-region-deployments/)):

| Model | Replication | Consistency | Write latency | RPO |
| --- | --- | --- | --- | --- |
| Default synchronous | Synchronous across regions | Transactional | High | No data loss |
| Geo-partitioning | Synchronous; partitions stay in region | Transactional | Low | No data loss; partial unavailability possible |
| xCluster | Asynchronous, unidirectional or bidirectional | Transactional | Low | Some data loss |
| Read replicas | Asynchronous, unidirectional | Timeline consistency | N/A (reads) | No data loss |

**Synchronous stretch.** A minimum of three nodes replicated across three regions with RF 3. A region failure fails over to the remaining regions. Writes are synchronously replicated. ([Synchronous multi region](https://docs.yugabyte.com/stable/explore/multi-region-deployments/synchronous-replication-ysql/)) Multi-DC docs describe the same stretch as the default Spanner-style configuration, and xCluster between two single-DC universes as the alternative when global consistency is not required. ([Multi-DC deployment](https://docs.yugabyte.com/stable/deploy/multi-dc/))

**Geo-partitioning.** Partition a table, then pin each partition with a tablespace. ([Row-level geo-partitioning](https://docs.yugabyte.com/stable/explore/multi-region-deployments/row-level-geo-partitioning/), [Tablespaces](https://docs.yugabyte.com/stable/explore/going-beyond-sql/tablespaces/)) That is schema work. The partitioning note covers the uniqueness and foreign-key consequences.

**xCluster.** Asynchronous replication between two universes, primary and standby, including transactional xCluster. ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/))

**Read replicas.** Optional clusters that serve reads. Data arrives asynchronously. Replicas do not participate in primary Raft and do not add primary fault tolerance. ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/)) `yugabyted` can add a read-replica cluster with `configure_read_replica`. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))

Kubernetes geo options are the multi-zone and multi-cluster pages in section 1. `yugabyted` also documents multi-zone and multi-region universes by setting `--cloud_location` on each node and then `configure data_placement --fault_tolerance=zone` or `region`. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))

A single-region RF 3 universe can still be zone-resilient if nodes sit in different zones. Zone is the default fault domain. ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/), [Synchronous replication](https://docs.yugabyte.com/stable/architecture/docdb-replication/replication/))

## 5. Backup, restore, and migrating from single-node to multi-node

Backups exist to recover from user or software error, disaster, and regulatory copies. Fault tolerance is separate: RF 3 already keeps copies across nodes. ([Backup and restore](https://docs.yugabyte.com/stable/manage/backup-restore/))

Documented backup and restore tools:

- **Distributed snapshots**, per YSQL database. In-cluster `restore_snapshot` “rolls back the database to the state which it had when the snapshot was created. The restore happens in-place.” In-cluster restore “only reverts data changes, but not schema changes.” Snapshots can be exported and imported into a different cluster. Import requires the target database not to exist, then schema apply, `import_snapshot`, and tablet file copy. ([Distributed snapshots](https://docs.yugabyte.com/stable/manage/backup-restore/snapshot-ysql/))
- **`ysql_dump` / `ysql_dumpall`.** SQL scripts that “can be used to reconstruct the database even on other machines and other architectures.” `ysql_dump` dumps one database. Roles need `ysql_dumpall`. Docs recommend snapshots for ordinary backup, and dump when SQL format is required or the target is not YugabyteDB. ([Export and import](https://docs.yugabyte.com/stable/manage/backup-restore/export-import-data-ysql/), [ysql_dump](https://docs.yugabyte.com/stable/admin/ysql-dump/))
- **Point-in-time recovery.** Inspect, clone, rewind, or restore to a moment in a retention window, after a snapshot schedule is enabled. ([Point-in-time recovery](https://docs.yugabyte.com/stable/manage/backup-restore/point-in-time-recovery/))
- **`yugabyted backup` / `restore`.** Per-database backup to NFS or object storage. Requires YB Controller and `--backup_daemon=true`. Not supported on macOS. Restore is described as restoring “a database in the YugabyteDB universe.” ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/)) Presence Compose does not pass `--backup_daemon=true`. Helm chart defaults leave `ybc.enabled: false`.
- **YBA restore.** “You can restore from a backup to a target universe.” The target can rename databases. Tablespace restore needs matching topology. ([Restore universe data](https://docs.yugabyte.com/stable/yugabyte-platform/back-up-restore-universes/restore-universe-data/))

Documented ways to grow a `yugabyted` universe:

- Create one node, then join more with `--join`. “To create a universe with multiple nodes, you first create a single node and then create additional nodes using the `--join` flag.” ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))
- Explore setup: start RF 1, join a second and third node; “`yugabyted` automatically applies a replication factor of `3` when a third node is added,” then `configure data_placement`. ([Run the examples](https://docs.yugabyte.com/stable/explore/cluster-setup-local/))
- Docker multi-node example starts three fresh containers on a Docker network, joining node 2 and 3 to node 1. Docker-based deployments are marked EA. The example does not start from an existing RF 1 data volume. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))
- `configure data_placement --rf` accepts `3` or `5`. ([yugabyted](https://docs.yugabyte.com/stable/reference/configuration/yugabyted/))

YBA can **increase** RF on VM universes and on Kubernetes universes that YBA manages directly. The Kubernetes Operator cannot change `replicationFactor` after create. ([Scale universes](https://docs.yugabyte.com/stable/yugabyte-platform/scale-deployments/edit-universe/), [YBA Kubernetes Operator](https://docs.yugabyte.com/stable/yugabyte-platform/anywhere-automation/yb-kubernetes-operator/))

YugabyteDB Voyager is documented for migrating **from PostgreSQL** (and, until October 2026, MySQL and Oracle) **into** YugabyteDB. It is not documented as a Yugabyte-to-Yugabyte topology migration tool. ([Migrate data](https://docs.yugabyte.com/stable/manage/data-migration/))

What the sources do **not** document: an in-place conversion of a Docker Compose RF 1 `yugabyted` volume into a Helm RF 3 universe; a Helm procedure that changes RF after install; `yugabyted restore` of an RF 1 backup onto a different RF 3 universe.

The documented portable paths off the current Compose universe are therefore dump/restore of database `presence`, snapshot export/import of that database, or YBA restore onto a target universe. Growing `yugabyted` in place is documented for `yugabyted` nodes that join the same universe, not for a jump from Compose `yugabyted` to Kubernetes Helm.

## 6. PostgreSQL compatibility surface Presence currently relies on

YSQL “is wire-format compatible with PostgreSQL. The default port for YSQL is 5433.” ([Query layer](https://docs.yugabyte.com/stable/architecture/query-layer/)) The query layer reuses PostgreSQL 15. `version()` reports `PostgreSQL 15.2-YB...`. Some PostgreSQL features “specific to the PostgreSQL monolithic SQL database architecture might not be supported.” ([YSQL API](https://docs.yugabyte.com/stable/api/ysql/)) Client drivers listed for YSQL “use libpq” in most cases, against PostgreSQL 15. ([PostgreSQL client drivers](https://docs.yugabyte.com/stable/develop/drivers-orms/ysql-client-drivers/))

`ysqlsh` default port is 5433. Default user and database are `yugabyte`. ([ysqlsh](https://docs.yugabyte.com/stable/api/ysqlsh/)) Checklist client ports are 5433 for YSQL. ([Deployment checklist](https://docs.yugabyte.com/stable/deploy/checklist/), [Default ports](https://docs.yugabyte.com/stable/reference/configuration/default-ports/)) Helm and Kubernetes client docs use 5433. ([Open source Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/single-zone/oss/helm-chart/), [Connect clients to Kubernetes](https://docs.yugabyte.com/stable/deploy/kubernetes/clients/))

When YSQL Connection Manager is enabled, “it uses the port 5433, and the backend database is assigned a random free port.” Port 6433 is the PostgreSQL backend port used when connecting past the manager. ([YSQL Connection Manager setup](https://docs.yugabyte.com/stable/additional-features/connection-manager-ysql/ycm-setup/)) Presence’s host port 5433 matches the documented client port with or without Connection Manager.

`CREATE DATABASE` is documented, including `OWNER`, `CONNECTION LIMIT`, and `COLOCATION`. ([CREATE DATABASE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_database/)) Explore docs: “A YugabyteDB cluster can manage multiple databases and each database is isolated from the others.” Default database is `yugabyte`. ([Databases, schemas, and tables](https://docs.yugabyte.com/stable/explore/ysql-language-features/databases-schemas-tables/)) Presence Compose init runs `CREATE DATABASE presence` and connects with `postgres://...@...:5433/presence`. That matches the documented YSQL client URL shape. The Diesel example uses `DATABASE_URL=postgres://yugabyte:yugabyte@localhost:5433/ysql_diesel`. ([Diesel ORM](https://docs.yugabyte.com/stable/develop/drivers-orms/rust/diesel/))

`SERIAL` is listed as supported. Presence migrations use `SERIAL PRIMARY KEY`. ([SQL feature support](https://docs.yugabyte.com/stable/api/ysql/sql-feature-support/), Presence `migrations/postgres/2026-12-23-160000_create_applications/up.sql`)

Documented gotchas that apply to ORM and migration tools:

- **Diesel vs smart driver.** “YugabyteDB's YSQL API is fully compatible with Diesel ORM.” “Diesel is not compatible with the YugabyteDB Rust smart driver” because Diesel uses `pq-sys`. The recommended Rust path is the Yugabyte rust-postgres smart driver (`yb-postgres` / `yb-tokio-postgres`). ([Rust drivers and ORMs](https://docs.yugabyte.com/stable/develop/drivers-orms/rust/), [Diesel ORM](https://docs.yugabyte.com/stable/develop/drivers-orms/rust/diesel/)) Presence uses Diesel 1.4.5. The official Diesel page still shows Diesel 1.4.4.
- **DDL sequences and pools.** After a DDL completes, the next DDL on a different connection may rarely fail with `duplicate key value violates unique constraint "pg_attribute_relid_attnum_index"`. “It is recommended to use a single connection while running a sequence of DDL operations,” as Flyway or Active Record scripts do. ([YSQL client best practices](https://docs.yugabyte.com/stable/develop/best-practices-develop/clients/))
- **Transactional DDL** is EA and disabled by default (`ysql_yb_ddl_transaction_block_enabled`). Concurrent DDLs on the same database are unsupported. Database and tablespace DDLs are disallowed inside a transaction block, as in PostgreSQL. ([Transactional DDL](https://docs.yugabyte.com/stable/architecture/transactions/transactional-ddl/))
- **Isolation.** YSQL supports Serializable, Snapshot, and Read Committed. For new universes on v2025.2 or later, Read Committed is enabled by default when deploying with `yugabyted`, YBA, or Aeon. ([Isolation levels](https://docs.yugabyte.com/stable/architecture/transactions/isolation-levels/))
- **Connection Manager sequences.** If Connection Manager is enabled later, `currval` / `lastval` need `ysql_conn_mgr_sequence_support_mode=session`. Presence `SERIAL` ids make that relevant only if Connection Manager is turned on. ([YSQL Connection Manager setup](https://docs.yugabyte.com/stable/additional-features/connection-manager-ysql/ycm-setup/))
- **New nodes and pools.** After TServers are added, pools must recycle connections. ([YSQL client best practices](https://docs.yugabyte.com/stable/develop/best-practices-develop/clients/))

The drivers-and-ORMs index lists Diesel for Rust. It does not list SeaORM or sqlx. ([Drivers and ORMs](https://docs.yugabyte.com/stable/develop/drivers-orms/))

## 7. Shared universe vs database-per-application vs schema-per-application

Product isolation objects, as documented:

**Universe / cluster.** One primary cluster. Many YSQL databases can live in it. Masters store “Namespaces (database names)” and “User roles and permissions.” ([YB-Master](https://docs.yugabyte.com/stable/architecture/yb-master/))

**Database (YSQL namespace).** “A namespace in YSQL is referred to as a database and is logically identical to a namespace in other RDBMS (such as PostgreSQL).” ([Key concepts](https://docs.yugabyte.com/stable/architecture/key-concepts/)) “A database is the highest level of data organization” inside YSQL. “Each database is isolated from the others.” ([Databases, schemas, and tables](https://docs.yugabyte.com/stable/explore/ysql-language-features/databases-schemas-tables/)) `CREATE DATABASE` can set `CONNECTION LIMIT`. ([CREATE DATABASE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_database/)) Connection-limit docs say to “map a tenant to a database and a user” and rate-limit connections per database. The limit is stored in the catalog; connection counts are tracked per node, so a limit of 1 on a 3-node cluster can still allow 3 connections. ([Rate limiting connections](https://docs.yugabyte.com/stable/develop/quality-of-service/limiting-connections/))

**Schema.** “A schema is a logical container in a database.” Default schema is `public`. Schemas avoid name conflicts inside one database. `CREATE SCHEMA` creates a schema “in the current database.” ([Databases, schemas, and tables](https://docs.yugabyte.com/stable/explore/ysql-language-features/databases-schemas-tables/), [CREATE SCHEMA](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_create_schema/)) Presence migrations do not run `CREATE SCHEMA`; tables land in `public`.

**Roles.** Roles hold privileges and can be granted to other roles. Users are roles with `LOGIN`. Default superusers are `yugabyte` and `postgres`. Grants include schema `USAGE` and table privileges. ([RBAC overview](https://docs.yugabyte.com/stable/secure/authorization/rbac-model/), [Grant privileges](https://docs.yugabyte.com/stable/secure/authorization/ysql-grant-permissions/), [Databases, schemas, and tables](https://docs.yugabyte.com/stable/explore/ysql-language-features/databases-schemas-tables/)) SQL feature support lists users, roles, and privileges. ([SQL feature support](https://docs.yugabyte.com/stable/api/ysql/sql-feature-support/))

What that means as product capability, without adding policy:

| Isolation choice | What Yugabyte provides | What it does not provide |
| --- | --- | --- |
| Shared universe, one database per application | Separate databases; catalog isolation; per-database connection limits; per-database snapshots and dumps | Separate RF, separate nodes, or separate failure domains |
| Shared database, one schema per application | Name separation inside one database; schema `USAGE` grants | Database-level isolation; a schema is not a namespace in the Yugabyte glossary |
| Dedicated universe per application | Separate masters, TServers, RF, backups, and failure domain | Documented as a deployment choice, not as a YSQL object |

Docs do not say that two applications must share a universe, or that they must not. They document that one cluster can host multiple isolated databases, and that a universe is the deployment unit for replication and nodes.

fedblog’s BaseX store is outside Yugabyte. Presence’s database `presence` is a YSQL database on the current RF 1 universe. Another application could later use a different database on the same universe, or a different universe, without Yugabyte requiring a Presence schema change, as long as Presence keeps connecting to its own database name.

## 8. What can stay infrastructure later vs what connection and schema choices lock in now

**Can stay infrastructure later**, because docs treat them as cluster operations:

- Node / pod count, TServer scale-out, CPU, memory, disk, storage class.
- Helm vs YBA vs `yugabyted` vs the Kubernetes Operator, as long as the client still speaks YSQL on 5433.
- Single-zone vs multi-zone vs multi-cluster placement, and `--cloud_location` labels.
- RF increase on YBA-managed universes (cannot decrease; Operator cannot change RF).
- Connection Manager, smart drivers, load balancers, and pool recycle settings. Client port can stay 5433.
- Backup daemon / YB Controller, snapshot schedules, PITR, YBA backup storage.
- Tablespaces and later geo placement of existing tables, if uniqueness and keys do not have to change. See the partitioning note.
- Moving Presence from a shared universe to a dedicated universe, if the application only needs a YSQL URL, a database name, and credentials. Dump, snapshot import, or YBA restore are the documented data paths.

**Application choices that lock in now:**

- **YSQL, port 5433, PostgreSQL URL, database name `presence`.** Changing host is cheap. Changing API (YCQL) or database name is an application and migration change.
- **Default schema `public`.** A later schema-per-application layout needs `search_path` or qualified names in every query and migration.
- **Role and password.** Compose uses superuser `yugabyte`. A later least-privilege role is a grant change; baking superuser into the app is harder to unwind.
- **Diesel on `pq-sys`.** Documented as incompatible with the Rust smart driver. Cluster-aware load balancing then needs a pooler, a Kubernetes Service, or a driver change.
- **Migration runner connection behaviour.** DDL sequences should use one connection. A pooled migrator can hit the documented catalog race.
- **`SERIAL` primary keys.** Supported. Connection Manager later needs sequence-mode flags if `currval`/`lastval` are used.
- **Unpartitioned unique keys.** Geo-partitioning later requires partition keys in PK/UNIQUE. That is schema lock-in, covered in the partitioning note.
- **Colocated database.** `CREATE DATABASE ... COLOCATION = true` is a documented database option. Presence init does not set it.

Presence can keep the current YSQL schema, database name, and Diesel connection while the universe grows from RF 1 `yugabyted` to RF 3 Kubernetes. The application does not need to know master vs TServer counts. It does need a reachable YSQL endpoint, a database, and a role.

## Unknowns

Primary sources were silent, or only partly explicit, on these points:

- No page documents converting a Docker Compose RF 1 `yugabyted` volume in place into a Kubernetes RF 3 Helm universe.
- The OSS Helm page documents scaling `replicas.tserver`. It does not document changing RF after install.
- `yugabyted restore` is described as restoring a database in the universe. Cross-universe RF 1 to RF 3 restore is documented for YBA target universes, not for `yugabyted restore`.
- Snapshot `import_snapshot` is documented onto a different cluster. Docs do not state RF or version constraints for that import, beyond YBA’s rule that a stable-track backup restores to a higher stable-track version unless version checks are skipped.
- The OSS Kubernetes Operator page does not document topology, RF, or ports. Detail lives on GitHub, which this note did not treat as the docs site.
- Official Diesel docs still show Diesel 1.4.4. Presence uses 1.4.5. There is no SeaORM or sqlx page.
- Docs do not list Presence-specific ORM failures beyond the general DDL-pool, transactional-DDL, isolation, and Diesel/smart-driver notes.
- Docs do not define CPU/memory quotas per YSQL database. Isolation documented at database level is catalog isolation, grants, and connection limits.
- Docs do not say whether a Helm RF 3 universe can attach the existing Compose data directory. The documented data path is dump, snapshot export/import, or YBA restore.
- YBA restore requires the target to have enough nodes. Docs do not spell out a minimum RF on the target relative to the source RF.
