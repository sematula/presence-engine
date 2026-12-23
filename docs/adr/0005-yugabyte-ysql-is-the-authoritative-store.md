---
status: accepted
---

# Yugabyte YSQL is the authoritative store

Presence Engine stores its authoritative records in YugabyteDB YSQL, currently database `presence`. Consuming programs such as fedblog receive copies only over ActivityPub and keep their own stores. Considered and rejected: leaving Yugabyte as a later candidate while the tree already runs on YSQL; letting consuming programs read Presence tables; treating a shared Yugabyte cluster as a shared application database. A later shared cluster remains an operations choice. Presence still connects only to its own database. See [the architectural direction](../architecture-direction.md) and [ADR 0001](0001-presence-engine-is-independent-of-consuming-applications.md).
