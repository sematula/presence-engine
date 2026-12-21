use crate::{
    blogs::Blog, posts::Post, schema::log_entries, users::User, Connection, Error, Result,
};
use chrono::{NaiveDateTime, Utc};
use diesel::{self, ExpressionMethods, QueryDsl, RunQueryDsl};

#[derive(Queryable, Identifiable, Clone, AsChangeset, Debug)]
#[table_name = "log_entries"]
#[changeset_options(treat_none_as_null = "true")]
pub struct LogEntry {
    pub id: i32,
    pub blog_id: i32,
    pub author_id: i32,
    pub statement: String,
    pub url: Option<String>,
    pub article_id: Option<i32>,
    pub creation_date: NaiveDateTime,
}

#[derive(Insertable)]
#[table_name = "log_entries"]
pub struct NewLogEntry {
    pub blog_id: i32,
    pub author_id: i32,
    pub statement: String,
    pub url: Option<String>,
    pub article_id: Option<i32>,
    pub creation_date: Option<NaiveDateTime>,
}

impl LogEntry {
    get!(log_entries);

    pub fn insert(conn: &Connection, mut new: NewLogEntry) -> Result<Self> {
        if new.creation_date.is_none() {
            new.creation_date = Some(Utc::now().naive_utc());
        }
        diesel::insert_into(log_entries::table)
            .values(new)
            .execute(conn)?;
        Self::last(conn)
    }

    last!(log_entries);

    pub fn update(&self, conn: &Connection) -> Result<Self> {
        diesel::update(self).set(self).execute(conn)?;
        Self::get(conn, self.id)
    }

    pub fn delete(&self, conn: &Connection) -> Result<()> {
        diesel::delete(self).execute(conn)?;
        Ok(())
    }

    pub fn count_for_blog(conn: &Connection, blog: &Blog) -> Result<i64> {
        log_entries::table
            .filter(log_entries::blog_id.eq(blog.id))
            .count()
            .get_result(conn)
            .map_err(Error::from)
    }

    pub fn blog_page(conn: &Connection, blog: &Blog, (min, max): (i32, i32)) -> Result<Vec<Self>> {
        log_entries::table
            .filter(log_entries::blog_id.eq(blog.id))
            .order(log_entries::creation_date.desc())
            .then_order_by(log_entries::id.desc())
            .offset(min.into())
            .limit((max - min).into())
            .load::<Self>(conn)
            .map_err(Error::from)
    }

    pub fn recents_for_blog(conn: &Connection, blog: &Blog, limit: i64) -> Result<Vec<Self>> {
        log_entries::table
            .filter(log_entries::blog_id.eq(blog.id))
            .order(log_entries::creation_date.desc())
            .then_order_by(log_entries::id.desc())
            .limit(limit)
            .load::<Self>(conn)
            .map_err(Error::from)
    }

    pub fn get_blog(&self, conn: &Connection) -> Result<Blog> {
        Blog::get(conn, self.blog_id)
    }

    pub fn get_author(&self, conn: &Connection) -> Result<User> {
        User::get(conn, self.author_id)
    }

    pub fn get_article(&self, conn: &Connection) -> Result<Option<Post>> {
        match self.article_id {
            Some(id) => Post::get(conn, id).map(Some),
            None => Ok(None),
        }
    }
}
