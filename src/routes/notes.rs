use rocket::form::Form;
use rocket::response::{Flash, Redirect};
use presence_models::i18n::I18n;
use std::borrow::Cow;
use std::collections::HashMap;
use validator::{Validate, ValidationError, ValidationErrors};

use crate::routes::{errors::ErrorPage, HostName, Page, RespondOrRedirect};
use crate::template_utils::{IntoContext, Ructe};
use crate::utils::requires_login;
use presence_common::activity_pub::{broadcast, ActivityStream, ApRequest};
use presence_models::{
    blogs::Blog,
    db_conn::DbConn,
    notes::Note,
    organizations::{content_visible_on_host, Organization},
    posts::Post,
    users::User,
    PresenceRocket, CONFIG,
};

#[derive(Default, FromForm, Validate)]
pub struct NoteForm {
    #[validate(length(
        min = 1,
        max = 500,
        message = "A note needs a statement of at most 500 characters"
    ))]
    pub statement: String,
    pub url: Option<String>,
    pub article_id: Option<i32>,
    pub organization_id: Option<i32>,
}

fn published_articles(conn: &DbConn, blog: &Blog) -> Result<Vec<Post>, ErrorPage> {
    Ok(Post::get_for_blog(conn, blog)?)
}

fn member_orgs(conn: &DbConn, user: &User) -> Result<Vec<Organization>, ErrorPage> {
    Ok(Organization::find_for_member(conn, user)?)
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
    user: &User,
    form: &NoteForm,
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

    if let Some(organization_id) = form.organization_id {
        match Organization::get(conn, organization_id) {
            Ok(org) if org.is_member(conn, user).unwrap_or(false) => {}
            _ => {
                errors.add(
                    "organization_id",
                    ValidationError {
                        code: Cow::from("invalid_organization"),
                        message: Some(Cow::from(
                            "Choose an organization you belong to, or leave the organization empty.",
                        )),
                        params: HashMap::new(),
                    },
                );
            }
        }
    }
}

fn require_author(conn: &DbConn, rockets: &PresenceRocket, blog: &Blog) -> Result<User, Ructe> {
    let intl = &rockets.intl.catalog;
    match rockets.user.clone() {
        Some(user) if user.is_author_in(conn, blog).unwrap_or(false) => Ok(user),
        Some(_) => Err(render!(errors::not_authorized(
            &(conn, rockets).to_context(),
            i18n!(intl, "You are not an author of this blog.")
        ))),
        None => Err(render!(errors::not_authorized(
            &(conn, rockets).to_context(),
            i18n!(intl, "You need to be logged in to write a note.")
        ))),
    }
}

fn load_note(conn: &DbConn, blog: &Blog, id: i32) -> Result<Note, ErrorPage> {
    let note = Note::get(conn, id)?;
    if note.blog_id != blog.id {
        Err(presence_models::Error::NotFound.into())
    } else {
        Ok(note)
    }
}

fn federate_note<A>(rockets: &PresenceRocket, user: User, act: A, conn: &DbConn)
where
    A: activitystreams::markers::Activity + serde::Serialize + Send + 'static,
{
    if let Ok(dest) = User::one_by_instance(conn) {
        rockets
            .worker
            .execute(move || broadcast(&user, act, dest, CONFIG.proxy().cloned()));
    }
}

#[get("/~/<blog>/log?<page>")]
pub fn list(
    blog: String,
    page: Option<Page>,
    host: HostName,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<Ructe, ErrorPage> {
    let page = page.unwrap_or_default();
    let blog = Blog::find_by_fqn(&conn, &blog)?;
    let mut entries = Note::blog_page(&conn, &blog, page.limits())?;
    entries.retain(|note| content_visible_on_host(&conn, &host.0, note.organization_id));
    let count = Note::count_for_blog(&conn, &blog)?;
    let authors = blog.list_authors(&conn)?;

    Ok(render!(notes::list(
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
        &i18n!(i18n.catalog, "To write a note, you need to be logged in"),
        uri!(new(blog = blog)),
    )
}

#[get("/~/<blog>/log/new", rank = 1)]
pub fn new(blog: String, conn: DbConn, rockets: PresenceRocket) -> Result<Ructe, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    let user = match require_author(&conn, &rockets, &blog_model) {
        Ok(user) => user,
        Err(page) => return Ok(page),
    };
    let articles = published_articles(&conn, &blog_model)?;
    let orgs = member_orgs(&conn, &user)?;
    Ok(render!(notes::new(
        &(&conn, &rockets).to_context(),
        i18n!(rockets.intl.catalog, "New note"),
        blog_model,
        false,
        None,
        &NoteForm::default(),
        ValidationErrors::default(),
        articles,
        orgs
    )))
}

#[post("/~/<blog>/log/new", data = "<form>")]
pub fn create(
    blog: String,
    form: Form<NoteForm>,
    conn: DbConn,
    rockets: PresenceRocket,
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
    validate_form(&conn, &blog_model, &user, &form, &mut errors);

    if !errors.is_empty() {
        let articles = published_articles(&conn, &blog_model)?;
        let orgs = member_orgs(&conn, &user)?;
        return Ok(render!(notes::new(
            &(&conn, &rockets).to_context(),
            i18n!(rockets.intl.catalog, "New note"),
            blog_model,
            false,
            None,
            &form,
            errors,
            articles,
            orgs
        ))
        .into());
    }

    let note = Note::insert(
        &conn,
        &blog_model,
        &user,
        form.statement.trim().to_string(),
        normalize_url(form.url.clone()),
        form.article_id,
        form.organization_id,
    )?;
    if let Ok(act) = note.create_activity(&conn) {
        federate_note(&rockets, user, act, &conn);
    }

    Ok(Flash::success(
        Redirect::to(uri!(details(blog = blog_model.fqn, id = note.id))),
        i18n!(rockets.intl.catalog, "Your note has been published."),
    )
    .into())
}

#[get("/~/<blog>/log/<id>", rank = 4)]
pub fn details(
    blog: String,
    id: i32,
    host: HostName,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<Ructe, ErrorPage> {
    let blog = Blog::find_by_fqn(&conn, &blog)?;
    let note = load_note(&conn, &blog, id)?;
    if !content_visible_on_host(&conn, &host.0, note.organization_id) {
        return Err(presence_models::Error::NotFound.into());
    }
    Ok(render!(notes::details(
        &(&conn, &rockets).to_context(),
        blog,
        note
    )))
}

#[get("/~/<blog>/log/<id>", rank = 3)]
pub fn activity_details(
    blog: String,
    id: i32,
    _ap: ApRequest,
    conn: DbConn,
) -> Result<ActivityStream<activitystreams::object::Note>, Option<String>> {
    let blog = Blog::find_by_fqn(&conn, &blog).map_err(|_| None)?;
    let note = Note::get(&conn, id).map_err(|_| None)?;
    if note.blog_id != blog.id {
        return Err(None);
    }
    Ok(ActivityStream::new(
        note.to_activity(&conn)
            .map_err(|_| String::from("Note serialization error"))?,
    ))
}

#[get("/~/<blog>/log/<id>/edit", rank = 2)]
pub fn edit_auth(blog: String, id: i32, i18n: I18n) -> Flash<Redirect> {
    requires_login(
        &i18n!(i18n.catalog, "To edit a note, you need to be logged in"),
        uri!(edit(blog = blog, id = id)),
    )
}

#[get("/~/<blog>/log/<id>/edit", rank = 1)]
pub fn edit(
    blog: String,
    id: i32,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<Ructe, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    let user = match require_author(&conn, &rockets, &blog_model) {
        Ok(user) => user,
        Err(page) => return Ok(page),
    };
    let note = load_note(&conn, &blog_model, id)?;
    let articles = published_articles(&conn, &blog_model)?;
    let orgs = member_orgs(&conn, &user)?;
    Ok(render!(notes::new(
        &(&conn, &rockets).to_context(),
        i18n!(rockets.intl.catalog, "Edit note"),
        blog_model,
        true,
        Some(note.clone()),
        &NoteForm {
            statement: note.statement(),
            url: note.url,
            article_id: note.article_id,
            organization_id: note.organization_id,
        },
        ValidationErrors::default(),
        articles,
        orgs
    )))
}

#[post("/~/<blog>/log/<id>/edit", data = "<form>")]
pub fn update(
    blog: String,
    id: i32,
    form: Form<NoteForm>,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<RespondOrRedirect, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    let user = match require_author(&conn, &rockets, &blog_model) {
        Ok(user) => user,
        Err(page) => return Ok(page.into()),
    };
    let note = load_note(&conn, &blog_model, id)?;

    let mut errors = match form.validate() {
        Ok(_) => ValidationErrors::new(),
        Err(e) => e,
    };
    validate_form(&conn, &blog_model, &user, &form, &mut errors);

    if !errors.is_empty() {
        let articles = published_articles(&conn, &blog_model)?;
        let orgs = member_orgs(&conn, &user)?;
        return Ok(render!(notes::new(
            &(&conn, &rockets).to_context(),
            i18n!(rockets.intl.catalog, "Edit note"),
            blog_model,
            true,
            Some(note),
            &form,
            errors,
            articles,
            orgs
        ))
        .into());
    }

    let note = note.update_note(
        &conn,
        form.statement.trim().to_string(),
        normalize_url(form.url.clone()),
        form.article_id,
        form.organization_id,
    )?;
    if let Ok(act) = note.update_activity(&conn) {
        federate_note(&rockets, user, act, &conn);
    }

    Ok(Flash::success(
        Redirect::to(uri!(details(blog = blog_model.fqn, id = note.id))),
        i18n!(rockets.intl.catalog, "Your note has been updated."),
    )
    .into())
}

#[post("/~/<blog>/log/<id>/delete")]
pub fn delete(
    blog: String,
    id: i32,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<Flash<Redirect>, ErrorPage> {
    let blog_model = Blog::find_by_fqn(&conn, &blog)?;
    let user = match require_author(&conn, &rockets, &blog_model) {
        Ok(user) => user,
        Err(_) => {
            return Ok(Flash::error(
                Redirect::to(uri!(list(blog = blog_model.fqn, page = _))),
                i18n!(
                    rockets.intl.catalog,
                    "You are not allowed to delete this note."
                ),
            ));
        }
    };
    let note = load_note(&conn, &blog_model, id)?;
    if let Ok(act) = note.delete_activity(&conn) {
        federate_note(&rockets, user, act, &conn);
    }
    note.delete(&conn)?;
    Ok(Flash::success(
        Redirect::to(uri!(list(blog = blog_model.fqn, page = _))),
        i18n!(rockets.intl.catalog, "Your note has been deleted."),
    ))
}
