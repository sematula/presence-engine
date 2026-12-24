---
status: accepted
---

# Owner-only document writes

Every Presence-managed authoritative document has an owner recorded in Presence state. Only that owner, or an authenticated representative authorized to act for the owner, may modify or delete the document. All other writes are denied. Authorship, `attributedTo`, blog collaboration, Application registration, federation, inbox delivery, and possession of a projection do not confer write authority. Submitted ownership metadata cannot establish ownership. Read access is a separate decision. This is an early implementation requirement; granular ACLs, locks, and mutation protocols stay later work. See [authorization](../authorization.md).
