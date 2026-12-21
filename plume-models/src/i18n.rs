use rocket::outcome::try_outcome;
use gettext::Catalog;
use rocket::{
    request::{FromRequest, Outcome, Request},
    State,
};

/// Catalogs loaded from gettext `.mo` files, keyed by language code.
pub type Catalogs = Vec<(&'static str, Catalog)>;

/// Request guard that selects a gettext catalog from `Accept-Language`.
#[derive(Clone)]
pub struct I18n {
    pub catalog: Catalog,
}

fn negotiate<'a>(header: Option<&str>, catalogs: &'a Catalogs) -> &'a Catalog {
    if let Some(header) = header {
        for part in header.split(',') {
            let tag = part.split(';').next().unwrap_or("").trim();
            if tag.is_empty() {
                continue;
            }
            if let Some((_, catalog)) = catalogs.iter().find(|(lang, _)| *lang == tag) {
                return catalog;
            }
            if let Some(primary) = tag.split('-').next() {
                if let Some((_, catalog)) = catalogs.iter().find(|(lang, _)| *lang == primary) {
                    return catalog;
                }
            }
        }
    }
    catalogs
        .iter()
        .find(|(lang, _)| *lang == "en")
        .or_else(|| catalogs.first())
        .map(|(_, catalog)| catalog)
        .expect("i18n: no catalogs loaded")
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for I18n {
    type Error = ();

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let catalogs = try_outcome!(request.guard::<&State<Catalogs>>().await);
        let catalog = negotiate(request.headers().get_one("Accept-Language"), catalogs).clone();
        Outcome::Success(I18n { catalog })
    }
}
