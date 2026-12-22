use rocket::form::Form;
use rocket::response::{Flash, Redirect};
use validator::{Validate, ValidationErrors};

use crate::routes::{errors::ErrorPage, HostName, Page, RespondOrRedirect};
use crate::template_utils::{IntoContext, Ructe};
use crate::utils::requires_login;
use presence_common::activity_pub::{ActivityStream, ApRequest};
use presence_models::{
    db_conn::DbConn,
    instance::Instance,
    organizations::*,
    posts::Post,
    users::User,
    PresenceRocket,
};
use presence_models::i18n::I18n;
use presence_models::notes::Note;

#[derive(Default, FromForm, Validate)]
pub struct NewOrganizationForm {
    #[validate(length(min = 1))]
    pub actor_id: String,
    #[validate(length(min = 1))]
    pub title: String,
    pub summary: String,
}

#[derive(FromForm)]
pub struct DomainForm {
    pub hostname: String,
}

#[derive(FromForm)]
pub struct MemberForm {
    pub username: String,
}

#[get("/o/<name>?<page>", rank = 2)]
pub fn details(
    name: String,
    page: Option<Page>,
    host: HostName,
    conn: DbConn,
    rockets: PresenceRocket,
) -> Result<Ructe, ErrorPage> {
    let page = page.unwrap_or_default();
    let org = Organization::find_by_fqn(&conn, &name)?;
    if let Some(host_org) = org_for_host(&conn, &host.0) {
        if host_org.id != org.id {
            return Err(presence_models::Error::NotFound.into());
        }
    }
    let posts = Post::page_for_organization(&conn, org.id, page.limits())?;
    let count = Post::count_for_organization(&conn, org.id)?;
    let members = org.list_members(&conn)?;
    let domains = org.list_domains(&conn)?;
    Ok(render!(organizations::details(
        &(&conn, &rockets).to_context(),
        org,
        members,
        domains,
        posts,
        page.0,
        Page::total(count as i32)
    )))
}

#[get("/o/<name>", rank = 1)]
pub fn activity_details(
    name: String,
    _ap: ApRequest,
    conn: DbConn,
) -> Option<ActivityStream<serde_json::Value>> {
    let org = Organization::find_by_fqn(&conn, &name).ok()?;
    Some(ActivityStream::new(org.to_activity().ok()?))
}

#[get("/orgs/new")]
pub fn new(conn: DbConn, rockets: PresenceRocket, _user: User) -> Ructe {
    render!(organizations::new(
        &(&conn, &rockets).to_context(),
        &NewOrganizationForm::default(),
        ValidationErrors::default()
    ))
}

#[get("/orgs/new", rank = 2)]
pub fn new_auth(i18n: I18n) -> Flash<Redirect> {
    requires_login(
        &i18n!(
            i18n.catalog,
            "To create an organization, you need to be logged in"
        ),
        uri!(new),
    )
}

#[post("/orgs/new", data = "<form>")]
pub fn create(
    form: Form<NewOrganizationForm>,
    conn: DbConn,
    rockets: PresenceRocket,
    user: User,
) -> Result<RespondOrRedirect, ErrorPage> {
    let errors = match form.validate() {
        Ok(_) => ValidationErrors::new(),
        Err(e) => e,
    };
    if !errors.is_empty() {
        return Ok(render!(organizations::new(
            &(&conn, &rockets).to_context(),
            &form,
            errors
        ))
        .into());
    }
    let org = Organization::insert(
        &conn,
        Organization::new_local(
            form.actor_id.clone(),
            form.title.clone(),
            form.summary.clone(),
            Instance::get_local()?.id,
        )?,
    )?;
    Organization::add_member(&conn, org.id, user.id, true)?;
    Ok(Flash::success(
        Redirect::to(uri!(details(name = org.fqn, page = _))),
        i18n!(rockets.intl.catalog, "Your organization has been created."),
    )
    .into())
}

#[post("/o/<name>/domains", data = "<form>")]
pub fn add_domain(
    name: String,
    form: Form<DomainForm>,
    conn: DbConn,
    rockets: PresenceRocket,
    user: User,
) -> Result<Flash<Redirect>, ErrorPage> {
    let org = Organization::find_by_fqn(&conn, &name)?;
    if !org.is_member(&conn, &user)? {
        return Ok(Flash::error(
            Redirect::to(uri!(details(name = org.fqn, page = _))),
            i18n!(
                rockets.intl.catalog,
                "You are not a member of this organization."
            ),
        ));
    }
    org.add_domain(&conn, form.hostname.clone())?;
    Ok(Flash::success(
        Redirect::to(uri!(details(name = org.fqn, page = _))),
        i18n!(rockets.intl.catalog, "The domain has been attached."),
    ))
}

#[post("/o/<name>/members", data = "<form>")]
pub fn add_member(
    name: String,
    form: Form<MemberForm>,
    conn: DbConn,
    rockets: PresenceRocket,
    user: User,
) -> Result<Flash<Redirect>, ErrorPage> {
    let org = Organization::find_by_fqn(&conn, &name)?;
    if !org.is_member(&conn, &user)? {
        return Ok(Flash::error(
            Redirect::to(uri!(details(name = org.fqn, page = _))),
            i18n!(
                rockets.intl.catalog,
                "You are not a member of this organization."
            ),
        ));
    }
    let member = User::find_by_fqn(&conn, &form.username)?;
    Organization::add_member(&conn, org.id, member.id, false)?;
    Ok(Flash::success(
        Redirect::to(uri!(details(name = org.fqn, page = _))),
        i18n!(rockets.intl.catalog, "The member has been added."),
    ))
}
