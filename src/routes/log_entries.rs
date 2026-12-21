use rocket::form::Form;
use rocket::response::{Flash, Redirect};
use plume_models::i18n::I18n;
use std::borrow::Cow;
use std::collections::HashMap;
use validator::{Validate, ValidationError, ValidationErrors};

use crate::routes::{errors::ErrorPage, Page, RespondOrRedirect};
use crate::template_utils::{IntoContext, Ructe};
use crate::utils::requires_login;
use plume_models::{
    blogs::Blog, db_conn::DbConn, log_entries::*, posts::Post, users::User, PlumeRocket,
};

#[derive(Default, FromForm, Validate)]
pub struct LogEntryForm {
    #[validate(length(
        min = 1,
        max = 500,
        message = "A log entry needs a statement of at most 500 characters"
    ))]
    pub statement: String,
    pub url: Option<String>,
    pub article_id: Option<i32>,
}

fn published_articles(conn: &DbConn, blog: &Blog) -> Result<Vec<Post>, ErrorPage> {
    Ok(Post::get_for_blog(conn, blog)?)
}

fn normalize_url(url: Option<String>) -> Option<String> {
    url.and_then(|value| {
        let trimmed = value.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn validate_form(
    conn: &DbConn,
    blog: &Blog,
    form: &LogEntryForm,
    errors: &mut ValidationErrors,
) {
    if let Some(url) = normalize_url(form.url.clone()) {
        match url.starts_with("http://") || url.starts_with("https://") {
            true => {}
            false => {
                errors.add(
                    "url",
                    ValidationError {
                        code: Cow::from("invalid_url"),
                        message: Some(Cow::from("The URL must start with http:// or https://.")),
                        params: HashMap::new(),
                    },
                );
            }
        }
    }

    if let Some(article_id) = form.article_id {
        match Post::get(conn, article_id) {
            Ok(article) if article.blog_id == blog.id && article.published => {}
            _ => {
                errors.add(
                    "article_id",
                    ValidationError {
                        code: Cow::from("invalid_article"),
                        message: Some(Cow::from(
                            "Choose a published article from this blog, or leave the article empty.",
                        )),
                        params: HashMap::new(),
                    },
                );
            }
        }
    }
}

fn require_author(
    conn: &DbConn,
    rockets: &PlumeRocket,
    blog: &Blog,
) -> Result<User, Ructe> {
    let intl = &rockets.intl.catalog;
    match rockets.user.clone() {
        Some(user) if user.is_author_in(conn, blog).unwrap_or(false) => Ok(user),
        Some(_) => Err(render!(errors::not_authorized(
            &(conn, rockets).to_context(),
            i18n!(intl, "You are not an author of this blog.")
        ))),
        None => Err(render!(errors::not_authorized(
            &(conn, rockets).to_context(),
            i18n!(intl, "You need to be logged in to write a log entry.")
        ))),
    }
}

fn load_entry(conn: &DbConn, blog: &Blog, id: i32) -> Result<LogEntry, ErrorPage> {
    let entry = LogEntry::get(conn, id)?;
    if entry.blog_id != blog.id {
        Err(plume_models::Error::NotFound.into())
    } else {
        Ok(entry)
    }
}

#[get("/~/<blog>/log?<page>")]
pub fn list(
    blog: String,
    page: Option<Page>,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<Ructe, ErrorPage> {
    let page = page.unwrap_or_default();
    let blog = Blog::find_by_fqn(&conn, &blog)?;
    let entries = LogEntry::blog_page(&conn, &blog, page.limits())?;
    let count = LogEntry::count_for_blog(&conn, &blog)?;
    let authors = blog.list_authors(&conn)?;

    Ok(render!(log_entries::list(
        &(&conn, &rockets).to_context(),
        blog,
        &authors,
        entries,
        page.0,
        Page::total(count as i32)
    )))
}

#[get("/~/<blog>/log/new", rank = 2)]
pub fn new_auth(blog: String, i18n: I18n) -> Flash<Redirect> {
    requires_login(
        &i18n!(
            i18n.catalog,
            "To write a log entry, you need to be logged in"
        ),
        uri!(new(blog = blog)),
    )
}

#[get("/~/<blog>/log/new", rank = 1)]
pub fn new(blog: String, conn: DbConn, rockets: PlumeRocket) -> Result<Ructe, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    if let Err(page) = require_author(&conn, &rockets, &blog_model) {
        return Ok(page);
    }
    let articles = published_articles(&conn, &blog_model)?;
    Ok(render!(log_entries::new(
        &(&conn, &rockets).to_context(),
        i18n!(rockets.intl.catalog, "New log entry"),
        blog_model,
        false,
        None,
        &LogEntryForm::default(),
        ValidationErrors::default(),
        articles
    )))
}

#[post("/~/<blog>/log/new", data = "<form>")]
pub fn create(
    blog: String,
    form: Form<LogEntryForm>,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<RespondOrRedirect, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    let user = match require_author(&conn, &rockets, &blog_model) {
        Ok(user) => user,
        Err(page) => return Ok(page.into()),
    };

    let mut errors = match form.validate() {
        Ok(_) => ValidationErrors::new(),
        Err(e) => e,
    };
    validate_form(&conn, &blog_model, &form, &mut errors);

    if !errors.is_empty() {
        let articles = published_articles(&conn, &blog_model)?;
        return Ok(render!(log_entries::new(
            &(&conn, &rockets).to_context(),
            i18n!(rockets.intl.catalog, "New log entry"),
            blog_model,
            false,
            None,
            &form,
            errors,
            articles
        ))
        .into());
    }

    let entry = LogEntry::insert(
        &conn,
        NewLogEntry {
            blog_id: blog_model.id,
            author_id: user.id,
            statement: form.statement.trim().to_string(),
            url: normalize_url(form.url.clone()),
            article_id: form.article_id,
            creation_date: None,
        },
    )?;

    Ok(Flash::success(
        Redirect::to(uri!(details(blog = blog_model.fqn, id = entry.id))),
        i18n!(rockets.intl.catalog, "Your log entry has been published."),
    )
    .into())
}

#[get("/~/<blog>/log/<id>", rank = 3)]
pub fn details(
    blog: String,
    id: i32,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<Ructe, ErrorPage> {
    let blog = Blog::find_by_fqn(&conn, &blog)?;
    let entry = load_entry(&conn, &blog, id)?;
    Ok(render!(log_entries::details(
        &(&conn, &rockets).to_context(),
        blog,
        entry
    )))
}

#[get("/~/<blog>/log/<id>/edit", rank = 2)]
pub fn edit_auth(blog: String, id: i32, i18n: I18n) -> Flash<Redirect> {
    requires_login(
        &i18n!(
            i18n.catalog,
            "To edit a log entry, you need to be logged in"
        ),
        uri!(edit(blog = blog, id = id)),
    )
}

#[get("/~/<blog>/log/<id>/edit", rank = 1)]
pub fn edit(
    blog: String,
    id: i32,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<Ructe, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    if let Err(page) = require_author(&conn, &rockets, &blog_model) {
        return Ok(page);
    }
    let entry = load_entry(&conn, &blog_model, id)?;
    let articles = published_articles(&conn, &blog_model)?;
    Ok(render!(log_entries::new(
        &(&conn, &rockets).to_context(),
        i18n!(rockets.intl.catalog, "Edit log entry"),
        blog_model,
        true,
        Some(entry.clone()),
        &LogEntryForm {
            statement: entry.statement,
            url: entry.url,
            article_id: entry.article_id,
        },
        ValidationErrors::default(),
        articles
    )))
}

#[post("/~/<blog>/log/<id>/edit", data = "<form>")]
pub fn update(
    blog: String,
    id: i32,
    form: Form<LogEntryForm>,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<RespondOrRedirect, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    if let Err(page) = require_author(&conn, &rockets, &blog_model) {
        return Ok(page.into());
    }
    let mut entry = load_entry(&conn, &blog_model, id)?;

    let mut errors = match form.validate() {
        Ok(_) => ValidationErrors::new(),
        Err(e) => e,
    };
    validate_form(&conn, &blog_model, &form, &mut errors);

    if !errors.is_empty() {
        let articles = published_articles(&conn, &blog_model)?;
        return Ok(render!(log_entries::new(
            &(&conn, &rockets).to_context(),
            i18n!(rockets.intl.catalog, "Edit log entry"),
            blog_model,
            true,
            Some(entry),
            &form,
            errors,
            articles
        ))
        .into());
    }

    entry.statement = form.statement.trim().to_string();
    entry.url = normalize_url(form.url.clone());
    entry.article_id = form.article_id;
    entry.update(&conn)?;

    Ok(Flash::success(
        Redirect::to(uri!(details(blog = blog_model.fqn, id = entry.id))),
        i18n!(rockets.intl.catalog, "Your log entry has been updated."),
    )
    .into())
}

#[post("/~/<blog>/log/<id>/delete")]
pub fn delete(
    blog: String,
    id: i32,
    conn: DbConn,
    rockets: PlumeRocket,
) -> Result<Flash<Redirect>, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    if require_author(&conn, &rockets, &blog_model).is_err() {
        return Ok(Flash::error(
            Redirect::to(uri!(list(blog = blog_model.fqn, page = _))),
            i18n!(
                rockets.intl.catalog,
                "You are not allowed to delete this log entry."
            ),
        ));
    }
    let entry = load_entry(&conn, &blog_model, id)?;
    entry.delete(&conn)?;
    Ok(Flash::success(
        Redirect::to(uri!(list(blog = blog_model.fqn, page = _))),
        i18n!(rockets.intl.catalog, "Your log entry has been deleted."),
    ))
}
