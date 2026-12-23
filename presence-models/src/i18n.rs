use gettext::Catalog;

/// Catalogs loaded from gettext `.mo` files, keyed by language code.
pub type Catalogs = Vec<(&'static str, Catalog)>;

/// Selects a gettext catalog from `Accept-Language`.
#[derive(Clone)]
pub struct I18n {
    pub catalog: Catalog,
}

pub fn negotiate<'a>(header: Option<&str>, catalogs: &'a Catalogs) -> &'a Catalog {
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
