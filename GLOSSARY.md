# Presence

Presence is a publishing application. An instance hosts people, blogs, and organizations. People publish articles and notes on blogs. Organizations can be attached to that content. Comments are replies on articles.

## Language

**Instance**:
The Fediverse server that hosts local accounts and publications, identified by one public domain.
_Avoid_: Site, tenant, node

**Person**:
An account that can write, follow, and receive ActivityPub activities.
_Avoid_: User (when meaning the account as an actor), profile

**Blog**:
The required publication container for articles and notes. One author is individual publishing; several authors are collaboration. The blog is also the ActivityPub `Group` actor.
_Avoid_: Channel, site, group product

**Group**:
The people who author a blog.
_Avoid_: Team, organization, community product

**Organization**:
An ActivityPub `Organization` actor on the instance. Members may attach it to articles and notes. An aliased domain is an HTML view of that organization's content.
_Avoid_: Tenant, company account, second instance

**Article**:
Long-form published content on a blog. It federates as an ActivityPub `Article`.
_Avoid_: Post (when distinguishing from a note), page

**Note**:
A short update on a blog. It federates as a standalone ActivityPub `Note`. The blog log is the list of notes.
_Avoid_: Log entry, status, toot

**Comment**:
A reply on an article. It federates as an ActivityPub `Note` with `inReplyTo`.
_Avoid_: Note (when meaning a reply), response
