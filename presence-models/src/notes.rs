use crate::{
    ap_url, blogs::Blog, instance::Instance, posts::Post, posts::PostEvent::*,
    safe_string::SafeString, schema::posts, users::User, Connection, Error, Result, CONFIG,
    POST_CHAN,
};
use activitystreams::{
    activity::{Create, Delete, Update},
    base::Base,
    iri_string::types::IriString,
    object::{Note as AsNote, ObjectExt, Tombstone},
    prelude::*,
    time::OffsetDateTime,
};
use chrono::{NaiveDateTime, Utc};
use diesel::{self, ExpressionMethods, QueryDsl, RunQueryDsl};
use presence_common::{
    activity_pub::{
        inbox::{AsObject, FromId},
        Id, IntoId, ToAsString, ToAsUri, PUBLIC_VISIBILITY,
    },
    utils::iri_percent_encode_seg,
};
use riker::actors::{Publish, Tell};
use std::sync::Arc;

#[derive(Queryable, Identifiable, Clone, Debug)]
#[table_name = "posts"]
pub struct Note {
    pub id: i32,
    pub blog_id: Option<i32>,
    pub slug: String,
    pub title: String,
    pub content: SafeString,
    pub published: bool,
    pub license: String,
    pub creation_date: NaiveDateTime,
    pub ap_url: String,
    pub subtitle: String,
    pub source: String,
    pub cover_id: Option<i32>,
    pub kind: String,
    pub author_id: Option<i32>,
    pub url: Option<String>,
    pub article_id: Option<i32>,
    pub organization_id: Option<i32>,
    pub application_id: Option<i32>,
}

#[derive(Insertable)]
#[table_name = "posts"]
pub struct NewNote {
    pub blog_id: Option<i32>,
    pub slug: String,
    pub title: String,
    pub content: SafeString,
    pub published: bool,
    pub license: String,
    pub creation_date: Option<NaiveDateTime>,
    pub ap_url: String,
    pub subtitle: String,
    pub source: String,
    pub cover_id: Option<i32>,
    pub kind: String,
    pub author_id: Option<i32>,
    pub url: Option<String>,
    pub article_id: Option<i32>,
    pub organization_id: Option<i32>,
    pub application_id: Option<i32>,
}

impl Note {
    pub fn statement(&self) -> String {
        self.source.clone()
    }

    pub fn author_id(&self) -> i32 {
        self.author_id.unwrap_or(0)
    }

    pub fn get(conn: &Connection, id: i32) -> Result<Self> {
        posts::table
            .filter(posts::id.eq(id))
            .filter(posts::kind.eq("note"))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn find_by_ap_url(conn: &Connection, ap_url: &str) -> Result<Self> {
        posts::table
            .filter(posts::ap_url.eq(ap_url))
            .filter(posts::kind.eq("note"))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn last(conn: &Connection) -> Result<Self> {
        posts::table
            .filter(posts::kind.eq("note"))
            .order_by(posts::id.desc())
            .first(conn)
            .map_err(Error::from)
    }

    pub fn ap_url_for(blog: &Blog, id: i32) -> String {
        ap_url(&format!(
            "{}/~/{}/log/{}",
            CONFIG.base_url,
            iri_percent_encode_seg(&blog.fqn),
            id
        ))
    }

    pub fn insert(
        conn: &Connection,
        blog: &Blog,
        author: &User,
        statement: String,
        url: Option<String>,
        article_id: Option<i32>,
        organization_id: Option<i32>,
    ) -> Result<Self> {
        let now = Utc::now().naive_utc();
        diesel::insert_into(posts::table)
            .values(NewNote {
                blog_id: Some(blog.id),
                slug: format!("note-{}", now.timestamp()),
                title: statement.chars().take(500).collect(),
                content: SafeString::new(&statement),
                published: true,
                license: String::new(),
                creation_date: Some(now),
                ap_url: String::new(),
                subtitle: String::new(),
                source: statement,
                cover_id: None,
                kind: "note".into(),
                author_id: Some(author.id),
                url,
                article_id,
                organization_id,
                application_id: None,
            })
            .execute(conn)?;
        let mut note = Self::last(conn)?;
        let slug = format!("note-{}", note.id);
        let ap = Self::ap_url_for(blog, note.id);
        diesel::update(posts::table.filter(posts::id.eq(note.id)))
            .set((posts::slug.eq(&slug), posts::ap_url.eq(&ap)))
            .execute(conn)?;
        note.slug = slug;
        note.ap_url = ap;
        note.publish_published(conn);
        Ok(note)
    }

    pub fn update_note(
        &self,
        conn: &Connection,
        statement: String,
        url: Option<String>,
        article_id: Option<i32>,
        organization_id: Option<i32>,
    ) -> Result<Self> {
        diesel::update(posts::table.filter(posts::id.eq(self.id)))
            .set((
                posts::title.eq(statement.chars().take(500).collect::<String>()),
                posts::content.eq(SafeString::new(&statement)),
                posts::source.eq(statement),
                posts::url.eq(url),
                posts::article_id.eq(article_id),
                posts::organization_id.eq(organization_id),
            ))
            .execute(conn)?;
        let note = Self::get(conn, self.id)?;
        note.publish_updated(conn);
        Ok(note)
    }

    pub fn delete(&self, conn: &Connection) -> Result<()> {
        self.publish_deleted(conn);
        diesel::delete(posts::table.filter(posts::id.eq(self.id))).execute(conn)?;
        Ok(())
    }

    pub fn count_for_blog(conn: &Connection, blog: &Blog) -> Result<i64> {
        posts::table
            .filter(posts::kind.eq("note"))
            .filter(posts::blog_id.eq(blog.id))
            .count()
            .get_result(conn)
            .map_err(Error::from)
    }

    pub fn blog_page(conn: &Connection, blog: &Blog, (min, max): (i32, i32)) -> Result<Vec<Self>> {
        posts::table
            .filter(posts::kind.eq("note"))
            .filter(posts::blog_id.eq(blog.id))
            .order(posts::creation_date.desc())
            .then_order_by(posts::id.desc())
            .offset(min.into())
            .limit((max - min).into())
            .load::<Self>(conn)
            .map_err(Error::from)
    }

    pub fn backfill_ap_urls(conn: &Connection) -> Result<()> {
        let notes = posts::table
            .filter(posts::kind.eq("note"))
            .load::<Self>(conn)?;
        for note in notes {
            let blog = note.get_blog(conn)?;
            let ap = Self::ap_url_for(&blog, note.id);
            if note.ap_url != ap {
                diesel::update(posts::table.filter(posts::id.eq(note.id)))
                    .set(posts::ap_url.eq(ap))
                    .execute(conn)?;
            }
        }
        Ok(())
    }

    pub fn recents_for_blog(conn: &Connection, blog: &Blog, limit: i64) -> Result<Vec<Self>> {
        posts::table
            .filter(posts::kind.eq("note"))
            .filter(posts::blog_id.eq(blog.id))
            .order(posts::creation_date.desc())
            .then_order_by(posts::id.desc())
            .limit(limit)
            .load::<Self>(conn)
            .map_err(Error::from)
    }

    pub fn get_blog(&self, conn: &Connection) -> Result<Blog> {
        Blog::get(conn, self.blog_id.ok_or(Error::NotFound)?)
    }

    pub fn get_author(&self, conn: &Connection) -> Result<User> {
        User::get(conn, self.author_id())
    }

    pub fn get_article(&self, conn: &Connection) -> Result<Option<Post>> {
        match self.article_id {
            Some(id) => Post::get(conn, id).map(Some),
            None => Ok(None),
        }
    }

    pub fn to_activity(&self, conn: &Connection) -> Result<AsNote> {
        let mut attributed = Vec::new();
        if let Some(application_id) = self.application_id {
            attributed.push(
                crate::applications::Application::get(conn, application_id)?
                    .ap_url
                    .parse::<IriString>()?,
            );
        } else {
            let author = self.get_author(conn)?;
            let blog = self.get_blog(conn)?;
            attributed.push(author.ap_url.parse::<IriString>()?);
            attributed.push(blog.ap_url.parse::<IriString>()?);
        }
        let mut note = AsNote::new();
        note.set_id(self.ap_url.parse::<IriString>()?);
        if self.application_id.is_some() {
            note.set_content(self.content.get().clone());
        } else {
            note.set_content(self.source.clone());
        }
        note.set_published(
            OffsetDateTime::from_unix_timestamp_nanos(self.creation_date.timestamp_nanos().into())
                .expect("OffsetDateTime"),
        );
        note.set_many_attributed_tos(attributed);
        note.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        if let Some(url) = &self.url {
            note.set_url(url.parse::<IriString>()?);
        }
        Ok(note)
    }

    pub fn create_activity(&self, conn: &Connection) -> Result<Create> {
        let author = self.get_author(conn)?;
        let note = self.to_activity(conn)?;
        let mut act = Create::new(
            author.ap_url.parse::<IriString>()?,
            Base::retract(note)?.into_generic()?,
        );
        act.set_id(format!("{}/activity", self.ap_url).parse::<IriString>()?);
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        act.set_many_ccs(vec![author.followers_endpoint.parse::<IriString>()?]);
        Ok(act)
    }

    pub fn update_activity(&self, conn: &Connection) -> Result<Update> {
        let author = self.get_author(conn)?;
        let note = self.to_activity(conn)?;
        let mut act = Update::new(
            author.ap_url.parse::<IriString>()?,
            Base::retract(note)?.into_generic()?,
        );
        act.set_id(
            format!("{}/activity/update", self.ap_url).parse::<IriString>()?,
        );
        Ok(act)
    }

    pub fn delete_activity(&self, conn: &Connection) -> Result<Delete> {
        let author = self.get_author(conn)?;
        let mut tombstone = Tombstone::new();
        tombstone.set_id(self.ap_url.parse::<IriString>()?);
        let mut act = Delete::new(
            author.ap_url.parse::<IriString>()?,
            Base::retract(tombstone)?.into_generic()?,
        );
        act.set_id(
            format!("{}/activity/delete", self.ap_url).parse::<IriString>()?,
        );
        Ok(act)
    }

    fn as_post(&self, conn: &Connection) -> Result<Post> {
        Post::get_any(conn, self.id)
    }

    fn publish_published(&self, conn: &Connection) {
        if let Ok(post) = self.as_post(conn) {
            POST_CHAN.tell(
                Publish {
                    msg: PostPublished(Arc::new(post)),
                    topic: "post.published".into(),
                },
                None,
            );
        }
    }

    fn publish_updated(&self, conn: &Connection) {
        if let Ok(post) = self.as_post(conn) {
            POST_CHAN.tell(
                Publish {
                    msg: PostUpdated(Arc::new(post)),
                    topic: "post.updated".into(),
                },
                None,
            );
        }
    }

    fn publish_deleted(&self, conn: &Connection) {
        if let Ok(post) = self.as_post(conn) {
            POST_CHAN.tell(
                Publish {
                    msg: PostDeleted(Arc::new(post)),
                    topic: "post.deleted".into(),
                },
                None,
            );
        }
    }
}

impl IntoId for Note {
    fn into_id(self) -> Id {
        Id::new(self.ap_url)
    }
}

impl FromId<Connection> for Note {
    type Error = Error;
    type Object = AsNote;

    fn from_db(conn: &Connection, id: &str) -> Result<Self> {
        Self::find_by_ap_url(conn, id)
    }

    fn from_activity(conn: &Connection, note: AsNote) -> Result<Self> {
        if note.in_reply_to().is_some() {
            return Err(Error::InvalidValue);
        }
        let ap_url = note
            .id_unchecked()
            .ok_or(Error::MissingApProperty)?
            .to_string();
        if let Ok(existing) = Self::find_by_ap_url(conn, &ap_url) {
            return Ok(existing);
        }
        let (blog, author) = note
            .attributed_to()
            .ok_or(Error::MissingApProperty)?
            .iter()
            .fold((None, None), |(blog, author), link| {
                if let Some(url) = link.id() {
                    match User::from_id(conn, url.as_str(), None, CONFIG.proxy()) {
                        Ok(u) => (blog, Some(u)),
                        Err(_) => (
                            blog.or_else(|| {
                                Blog::from_id(conn, url.as_str(), None, CONFIG.proxy()).ok()
                            }),
                            author,
                        ),
                    }
                } else {
                    (blog, author)
                }
            });
        let blog = blog.ok_or(Error::NotFound)?;
        let author = author.ok_or(Error::NotFound)?;
        let statement = note
            .content()
            .and_then(|content| content.to_as_string())
            .ok_or(Error::MissingApProperty)?;
        let url = note.url().and_then(|url| url.to_as_uri());
        let mut inserted = Self::insert(conn, &blog, &author, statement, url, None, None)?;
        diesel::update(posts::table.filter(posts::id.eq(inserted.id)))
            .set(posts::ap_url.eq(&ap_url))
            .execute(conn)?;
        inserted.ap_url = ap_url;
        inserted.publish_published(conn);
        Ok(inserted)
    }

    fn get_sender() -> &'static dyn presence_common::activity_pub::sign::Signer {
        Instance::get_local_instance_user().expect("Failed to local instance user")
    }
}

impl AsObject<User, Create, &Connection> for Note {
    type Error = Error;
    type Output = Self;

    fn activity(self, _conn: &Connection, _actor: User, _id: &str) -> Result<Self> {
        Ok(self)
    }
}

impl AsObject<User, Update, &Connection> for Note {
    type Error = Error;
    type Output = Self;

    fn activity(self, conn: &Connection, actor: User, _id: &str) -> Result<Self> {
        if self.author_id() != actor.id {
            return Err(Error::Unauthorized);
        }
        Self::get(conn, self.id)
    }
}

impl AsObject<User, Delete, &Connection> for Note {
    type Error = Error;
    type Output = ();

    fn activity(self, conn: &Connection, actor: User, _id: &str) -> Result<()> {
        if self.author_id() != actor.id {
            return Err(Error::Unauthorized);
        }
        self.delete(conn)
    }
}
