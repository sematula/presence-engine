---
status: accepted
---

# Application is a publication container

An Application is an ActivityPub `Application` actor with its own inbox, outbox, articles, and notes. Articles and notes on an Application do not require a blog. Presence stays independent of consuming applications: the engine capability is generic, and a deployment names the actor. Considered and rejected: keeping the blog as the only publication container and treating the Application as a view over blog content; backing the Application with a hidden blog.
