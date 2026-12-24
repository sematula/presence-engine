use crate::{
    ap_url,
    instance::{Instance, NewInstance},
    notes::Note,
    posts::Post,
    safe_string::SafeString,
    schema::{applications, posts},
    Connection, Error, Result, CONFIG, ITEMS_PER_PAGE,
};
use activitystreams::{
    activity::{Create, Delete, Update},
    actor::{ApActor, Application as AsApplication, AsApActor},
    base::{AnyBase, Base},
    collection::{OrderedCollection, OrderedCollectionPage},
    iri_string::types::IriString,
    object::{ObjectExt, Tombstone},
    prelude::*,
};
use presence_common::activity_pub::{
    broadcast,
    inbox::FromId,
    request::get,
    CustomApplication, PUBLIC_VISIBILITY,
};
use chrono::{NaiveDateTime, Utc};
use diesel::{self, ExpressionMethods, QueryDsl, RunQueryDsl, SaveChangesDsl};
use openssl::{
    hash::MessageDigest,
    pkey::{PKey, Private},
    rsa::Rsa,
    sign::{Signer, Verifier},
};
use presence_common::{
    activity_pub::sign,
    utils::{iri_percent_encode_seg, md_to_html},
};
use webfinger::*;

const APPLICATION_PREFIX: &str = "a";
const RESERVED_SLUGS: &[&str] = &["inbox", "outbox", "followers", "log"];

fn local_application_box(name: &str, box_name: &str) -> String {
    ap_url(&format!(
        "{}/{}/{}/{}",
        CONFIG.base_url,
        APPLICATION_PREFIX,
        iri_percent_encode_seg(name),
        box_name
    ))
}

#[derive(Insertable)]
#[table_name = "posts"]
struct NewApplicationContent {
    blog_id: Option<i32>,
    slug: String,
    title: String,
    content: SafeString,
    published: bool,
    license: String,
    creation_date: Option<NaiveDateTime>,
    ap_url: String,
    subtitle: String,
    source: String,
    cover_id: Option<i32>,
    kind: String,
    author_id: Option<i32>,
    url: Option<String>,
    article_id: Option<i32>,
    organization_id: Option<i32>,
    application_id: Option<i32>,
}

#[derive(Queryable, Identifiable, Clone, AsChangeset, Debug)]
#[changeset_options(treat_none_as_null = "true")]
pub struct Application {
    pub id: i32,
    pub actor_id: String,
    pub title: String,
    pub summary: String,
    pub outbox_url: String,
    pub inbox_url: String,
    pub instance_id: i32,
    pub creation_date: NaiveDateTime,
    pub ap_url: String,
    pub private_key: Option<String>,
    pub public_key: String,
    pub fqn: String,
    pub summary_html: SafeString,
}

#[derive(Default, Insertable)]
#[table_name = "applications"]
pub struct NewApplication {
    pub actor_id: String,
    pub title: String,
    pub summary: String,
    pub outbox_url: String,
    pub inbox_url: String,
    pub instance_id: i32,
    pub ap_url: String,
    pub private_key: Option<String>,
    pub public_key: String,
    pub fqn: String,
    pub summary_html: SafeString,
}

impl Application {
    pub fn new_local(
        actor_id: String,
        title: String,
        summary: String,
        instance_id: i32,
    ) -> Result<NewApplication> {
        let (pub_key, priv_key) = sign::gen_keypair();
        let (summary_html, _, _) = md_to_html(&summary, None, false, None);
        let fqn = iri_percent_encode_seg(&actor_id);
        Ok(NewApplication {
            actor_id,
            title,
            summary,
            instance_id,
            public_key: String::from_utf8(pub_key).or(Err(Error::Signature))?,
            private_key: Some(String::from_utf8(priv_key).or(Err(Error::Signature))?),
            fqn,
            summary_html: SafeString::new(&summary_html),
            ..NewApplication::default()
        })
    }

    pub fn insert(conn: &Connection, new: NewApplication) -> Result<Self> {
        diesel::insert_into(applications::table)
            .values(&new)
            .execute(conn)?;
        let mut application = if !new.fqn.is_empty() {
            Self::find_by_fqn(conn, &new.fqn)?
        } else if !new.ap_url.is_empty() {
            Self::find_by_ap_url(conn, &new.ap_url)?
        } else {
            Self::last(conn)?
        };
        if application.outbox_url.is_empty() {
            application.outbox_url = local_application_box(&application.actor_id, "outbox");
        }
        if application.inbox_url.is_empty() {
            application.inbox_url = local_application_box(&application.actor_id, "inbox");
        }
        if application.ap_url.is_empty() {
            application.ap_url = local_application_box(&application.actor_id, "");
        }
        if application.fqn.is_empty() {
            application.fqn = iri_percent_encode_seg(&application.actor_id);
        }
        application.save_changes(conn).map_err(Error::from)
    }

    pub fn last(conn: &Connection) -> Result<Self> {
        applications::table
            .order_by(applications::id.desc())
            .first(conn)
            .map_err(Error::from)
    }

    pub fn find_by_fqn(conn: &Connection, fqn: &str) -> Result<Self> {
        applications::table
            .filter(applications::fqn.eq(fqn))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn find_by_ap_url(conn: &Connection, ap_url: &str) -> Result<Self> {
        applications::table
            .filter(applications::ap_url.eq(ap_url))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn refetch(&self, conn: &Connection) -> Result<Self> {
        let activity = Self::fetch(&self.ap_url)?;
        let refreshed = Self::from_activity(conn, activity)?;
        Self::get(conn, refreshed.id)
    }

    fn fetch(url: &str) -> Result<CustomApplication> {
        let res = get(url, Self::get_sender(), CONFIG.proxy().cloned())?;
        let text = res.text()?;
        serde_json::from_str::<CustomApplication>(&text).map_err(|_| Error::SerDe)
    }

    pub fn get(conn: &Connection, id: i32) -> Result<Self> {
        applications::table
            .filter(applications::id.eq(id))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn webfinger(&self, conn: &Connection) -> Result<Webfinger> {
        let instance = Instance::get(conn, self.instance_id)?;
        Ok(Webfinger {
            subject: format!("acct:{}@{}", self.actor_id, instance.public_domain),
            aliases: vec![self.ap_url.clone()],
            links: vec![Link {
                rel: String::from("self"),
                mime_type: Some(String::from("application/activity+json")),
                href: Some(self.ap_url.clone()),
                template: None,
            }],
        })
    }

    pub fn to_activity(&self) -> Result<serde_json::Value> {
        let mut application = ApActor::new(self.inbox_url.parse()?, AsApplication::new());
        application.set_id(self.ap_url.parse::<IriString>()?);
        application.set_preferred_username(iri_percent_encode_seg(&self.actor_id));
        application.set_name(self.title.clone());
        application.set_outbox(self.outbox_url.parse()?);
        application.set_summary(self.summary_html.to_string());
        let mut value = serde_json::to_value(application).map_err(|_| Error::SerDe)?;
        value["publicKey"] = serde_json::json!({
            "id": format!("{}#main-key", self.ap_url),
            "owner": self.ap_url,
            "publicKeyPem": self.public_key,
        });
        Ok(value)
    }

    pub fn refresh_local_urls(&mut self, conn: &Connection) -> Result<()> {
        if !self.is_local() {
            return Ok(());
        }
        self.ap_url = local_application_box(&self.actor_id, "");
        self.inbox_url = local_application_box(&self.actor_id, "inbox");
        self.outbox_url = local_application_box(&self.actor_id, "outbox");
        self.save_changes::<Self>(conn).map(|_| ()).map_err(Error::from)
    }

    pub fn article_url(&self, slug: &str) -> String {
        ap_url(&format!(
            "{}/a/{}/{}/",
            CONFIG.base_url,
            iri_percent_encode_seg(&self.fqn),
            iri_percent_encode_seg(slug)
        ))
    }

    pub fn publish_article(
        &self,
        conn: &Connection,
        title: String,
        source: String,
        slug: Option<String>,
    ) -> Result<Post> {
        let slug = slug.unwrap_or_else(|| title.clone());
        if slug.is_empty() || RESERVED_SLUGS.contains(&slug.as_str()) {
            return Err(Error::InvalidValue);
        }
        let (html, _, _) = md_to_html(&source, None, false, None);
        diesel::insert_into(posts::table)
            .values(NewApplicationContent {
                blog_id: None,
                slug: slug.clone(),
                title,
                content: SafeString::new(&html),
                published: true,
                license: String::new(),
                creation_date: Some(Utc::now().naive_utc()),
                ap_url: self.article_url(&slug),
                subtitle: String::new(),
                source,
                cover_id: None,
                kind: "article".into(),
                author_id: None,
                url: None,
                article_id: None,
                organization_id: None,
                application_id: Some(self.id),
            })
            .execute(conn)?;
        let article = self.find_article(conn, &slug)?;
        self.deliver_create_article(conn, &article)?;
        Ok(article)
    }

    fn deliver_create_article(&self, conn: &Connection, article: &Post) -> Result<()> {
        let object = article.to_activity(conn)?;
        let mut act = Create::new(
            self.ap_url.parse::<IriString>()?,
            Base::retract(object)
                .map_err(|_| Error::SerDe)?
                .into_generic()
                .map_err(|_| Error::SerDe)?,
        );
        act.set_id(format!("{}/activity", article.ap_url).parse::<IriString>()?);
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        self.deliver_to_followers(conn, act)
    }

    fn deliver_to_followers<A>(&self, conn: &Connection, act: A) -> Result<()>
    where
        A: activitystreams::markers::Activity + serde::Serialize,
    {
        broadcast(
            self,
            act,
            self.followers(conn)?,
            CONFIG.proxy().cloned(),
        );
        Ok(())
    }

    pub fn find_article(&self, conn: &Connection, slug: &str) -> Result<Post> {
        posts::table
            .filter(posts::application_id.eq(self.id))
            .filter(posts::slug.eq(slug))
            .filter(posts::kind.eq("article"))
            .filter(posts::published.eq(true))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn note_url(&self, id: i32) -> String {
        ap_url(&format!(
            "{}/a/{}/log/{}/",
            CONFIG.base_url,
            iri_percent_encode_seg(&self.fqn),
            id
        ))
    }

    pub fn publish_note(&self, conn: &Connection, statement: String) -> Result<Note> {
        let now = Utc::now().naive_utc();
        let (html, _, _) = md_to_html(&statement, None, false, None);
        diesel::insert_into(posts::table)
            .values(NewApplicationContent {
                blog_id: None,
                slug: format!("note-{}", now.timestamp()),
                title: statement.chars().take(500).collect(),
                content: SafeString::new(&html),
                published: true,
                license: String::new(),
                creation_date: Some(now),
                ap_url: String::new(),
                subtitle: String::new(),
                source: statement,
                cover_id: None,
                kind: "note".into(),
                author_id: None,
                url: None,
                article_id: None,
                organization_id: None,
                application_id: Some(self.id),
            })
            .execute(conn)?;
        let mut note = Note::last(conn)?;
        let slug = format!("note-{}", note.id);
        let ap = self.note_url(note.id);
        diesel::update(posts::table.filter(posts::id.eq(note.id)))
            .set((posts::slug.eq(&slug), posts::ap_url.eq(&ap)))
            .execute(conn)?;
        note.slug = slug;
        note.ap_url = ap;
        self.deliver_create_note(conn, &note)?;
        Ok(note)
    }

    fn deliver_create_note(&self, conn: &Connection, note: &Note) -> Result<()> {
        let object = note.to_activity(conn)?;
        let mut act = Create::new(
            self.ap_url.parse::<IriString>()?,
            Base::retract(object)
                .map_err(|_| Error::SerDe)?
                .into_generic()
                .map_err(|_| Error::SerDe)?,
        );
        act.set_id(format!("{}/activity", note.ap_url).parse::<IriString>()?);
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        self.deliver_to_followers(conn, act)
    }

    pub fn find_note(&self, conn: &Connection, id: i32) -> Result<Note> {
        let note = Note::get(conn, id)?;
        if note.application_id != Some(self.id) {
            return Err(Error::NotFound);
        }
        Ok(note)
    }

    pub fn update_article(
        &self,
        conn: &Connection,
        slug: &str,
        title: Option<String>,
        source: Option<String>,
    ) -> Result<Post> {
        let article = self.find_article(conn, slug)?;
        let title = title.unwrap_or(article.title);
        let source = source.unwrap_or(article.source);
        let (html, _, _) = md_to_html(&source, None, false, None);
        diesel::update(posts::table.filter(posts::id.eq(article.id)))
            .set((
                posts::title.eq(title),
                posts::source.eq(source),
                posts::content.eq(SafeString::new(&html)),
            ))
            .execute(conn)?;
        let article = self.find_article(conn, slug)?;
        self.deliver_update_article(conn, &article)?;
        Ok(article)
    }

    pub fn update_note(&self, conn: &Connection, id: i32, statement: String) -> Result<Note> {
        let note = self.find_note(conn, id)?;
        let (html, _, _) = md_to_html(&statement, None, false, None);
        diesel::update(posts::table.filter(posts::id.eq(note.id)))
            .set((
                posts::title.eq(statement.chars().take(500).collect::<String>()),
                posts::content.eq(SafeString::new(&html)),
                posts::source.eq(statement),
            ))
            .execute(conn)?;
        let note = self.find_note(conn, id)?;
        self.deliver_update_note(conn, &note)?;
        Ok(note)
    }

    fn deliver_update_article(&self, conn: &Connection, article: &Post) -> Result<()> {
        let object = article.to_activity(conn)?;
        let mut act = Update::new(
            self.ap_url.parse::<IriString>()?,
            Base::retract(object)
                .map_err(|_| Error::SerDe)?
                .into_generic()
                .map_err(|_| Error::SerDe)?,
        );
        act.set_id(
            format!("{}/update-{}", article.ap_url, Utc::now().timestamp()).parse::<IriString>()?,
        );
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        self.deliver_to_followers(conn, act)
    }

    fn deliver_update_note(&self, conn: &Connection, note: &Note) -> Result<()> {
        let object = note.to_activity(conn)?;
        let mut act = Update::new(
            self.ap_url.parse::<IriString>()?,
            Base::retract(object)
                .map_err(|_| Error::SerDe)?
                .into_generic()
                .map_err(|_| Error::SerDe)?,
        );
        act.set_id(
            format!("{}/update-{}", note.ap_url, Utc::now().timestamp()).parse::<IriString>()?,
        );
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        self.deliver_to_followers(conn, act)
    }

    pub fn delete_article(&self, conn: &Connection, slug: &str) -> Result<()> {
        let article = self.find_article(conn, slug)?;
        let delete = self.delete_activity(&article.ap_url)?;
        diesel::delete(posts::table.filter(posts::id.eq(article.id))).execute(conn)?;
        self.deliver_to_followers(conn, delete)
    }

    pub fn delete_note(&self, conn: &Connection, id: i32) -> Result<()> {
        let note = self.find_note(conn, id)?;
        let delete = self.delete_activity(&note.ap_url)?;
        diesel::delete(posts::table.filter(posts::id.eq(note.id))).execute(conn)?;
        self.deliver_to_followers(conn, delete)
    }

    fn delete_activity(&self, object_id: &str) -> Result<Delete> {
        let mut tombstone = Tombstone::new();
        tombstone.set_id(object_id.parse::<IriString>()?);
        let mut act = Delete::new(
            self.ap_url.parse::<IriString>()?,
            Base::retract(tombstone)
                .map_err(|_| Error::SerDe)?
                .into_generic()
                .map_err(|_| Error::SerDe)?,
        );
        act.set_id(format!("{object_id}#delete").parse::<IriString>()?);
        act.set_many_tos(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        Ok(act)
    }

    fn published_count(&self, conn: &Connection) -> Result<i64> {
        posts::table
            .filter(posts::application_id.eq(self.id))
            .filter(posts::published.eq(true))
            .count()
            .get_result(conn)
            .map_err(Error::from)
    }

    fn published_objects(
        &self,
        conn: &Connection,
        (min, max): (i32, i32),
    ) -> Result<Vec<serde_json::Value>> {
        let rows = posts::table
            .filter(posts::application_id.eq(self.id))
            .filter(posts::published.eq(true))
            .order(posts::creation_date.desc())
            .then_order_by(posts::id.desc())
            .offset(min.into())
            .limit((max - min).into())
            .load::<Post>(conn)?;
        let mut objects = Vec::new();
        for row in rows {
            let value = if row.kind == "note" {
                serde_json::to_value(Note::get(conn, row.id)?.to_activity(conn)?)
                    .map_err(|_| Error::SerDe)?
            } else {
                serde_json::to_value(row.to_activity(conn)?).map_err(|_| Error::SerDe)?
            };
            objects.push(value);
        }
        Ok(objects)
    }

    pub fn outbox_collection(&self, conn: &Connection) -> Result<OrderedCollection> {
        let n_acts = self.published_count(conn)?;
        let mut coll = OrderedCollection::new();
        coll.set_total_items(n_acts as u64);
        coll.set_first(format!("{}?page=1", &self.outbox_url).parse::<IriString>()?);
        coll.set_last(
            format!(
                "{}?page={}",
                &self.outbox_url,
                (n_acts as u64 + ITEMS_PER_PAGE as u64 - 1) as u64 / ITEMS_PER_PAGE as u64
            )
            .parse::<IriString>()?,
        );
        Ok(coll)
    }

    pub fn outbox_collection_page(
        &self,
        conn: &Connection,
        (min, max): (i32, i32),
    ) -> Result<OrderedCollectionPage> {
        let objects = self.published_objects(conn, (min, max))?;
        let n_acts = self.published_count(conn)?;
        let mut coll = OrderedCollectionPage::new();
        coll.set_many_items(
            objects
                .iter()
                .filter_map(|value| AnyBase::from_arbitrary_json(value).ok()),
        );
        coll.set_part_of(self.outbox_url.parse::<IriString>()?);
        if min > 0 {
            coll.set_prev(
                format!("{}?page={}", &self.outbox_url, min / ITEMS_PER_PAGE)
                    .parse::<IriString>()?,
            );
        }
        if n_acts - i64::from(min) > i64::from(ITEMS_PER_PAGE) {
            coll.set_next(
                format!("{}?page={}", &self.outbox_url, min / ITEMS_PER_PAGE + 2)
                    .parse::<IriString>()?,
            );
        }
        Ok(coll)
    }

    fn get_keypair(&self) -> Result<PKey<Private>> {
        PKey::from_rsa(
            openssl::rsa::Rsa::private_key_from_pem(
                self.private_key
                    .as_ref()
                    .ok_or(Error::Signature)?
                    .as_bytes(),
            )
            .map_err(|_| Error::Signature)?,
        )
        .map_err(|_| Error::Signature)
    }
}

impl FromId<Connection> for Application {
    type Error = Error;
    type Object = CustomApplication;

    fn from_db(conn: &Connection, id: &str) -> Result<Self> {
        Self::find_by_ap_url(conn, id)
    }

    fn from_activity(conn: &Connection, activity: CustomApplication) -> Result<Self> {
        let actor = activity.ap_actor_ref();
        let username = actor
            .preferred_username()
            .ok_or(Error::MissingApProperty)?
            .to_string();
        if username.contains(&['<', '>', '&', '@', '\'', '"', ' ', '\t'][..]) {
            return Err(Error::InvalidValue);
        }
        let public_key = activity.ext_one.public_key.public_key_pem.to_string();
        let inbox_url = actor.inbox()?.to_string();
        let outbox_url = actor
            .outbox()?
            .ok_or(Error::MissingApProperty)?
            .to_string();
        let summary = activity
            .summary()
            .and_then(|prop| prop.as_single_xsd_string().map(str::to_string))
            .unwrap_or_default();
        let title = activity
            .name()
            .and_then(|prop| prop.as_single_xsd_string().map(str::to_string))
            .unwrap_or_else(|| username.clone());
        let (id, host) = {
            let any_base = activity.into_any_base()?;
            let id = any_base.id().ok_or(Error::MissingApProperty)?;
            (
                id.to_string(),
                id.authority_components()
                    .ok_or(Error::Url)?
                    .host()
                    .to_string(),
            )
        };
        if let Ok(existing) = Self::find_by_ap_url(conn, &id) {
            diesel::update(applications::table.filter(applications::id.eq(existing.id)))
                .set((
                    applications::public_key.eq(public_key),
                    applications::inbox_url.eq(inbox_url),
                    applications::outbox_url.eq(outbox_url),
                ))
                .execute(conn)?;
            return Self::get(conn, existing.id);
        }
        let instance = Instance::find_by_domain(conn, &host).or_else(|_| {
            Instance::insert(
                conn,
                NewInstance {
                    name: host.clone(),
                    public_domain: host.clone(),
                    local: false,
                    long_description: SafeString::new(""),
                    short_description: SafeString::new(""),
                    default_license: String::new(),
                    open_registrations: true,
                    short_description_html: String::new(),
                    long_description_html: String::new(),
                },
            )
        })?;
        let fqn = if instance.local {
            username.clone()
        } else {
            format!("{}@{}", username, instance.public_domain)
        };
        Self::insert(
            conn,
            NewApplication {
                actor_id: username,
                title,
                summary: summary.clone(),
                outbox_url,
                inbox_url,
                instance_id: instance.id,
                ap_url: id,
                private_key: None,
                public_key,
                fqn,
                summary_html: SafeString::new(&summary),
            },
        )
    }

    fn get_sender() -> &'static dyn presence_common::activity_pub::sign::Signer {
        Instance::get_local_instance_user().expect("Failed to local instance user")
    }
}

impl presence_common::activity_pub::sign::Signer for Application {
    fn get_key_id(&self) -> String {
        format!("{}#main-key", self.ap_url)
    }

    fn sign(&self, to_sign: &str) -> sign::Result<Vec<u8>> {
        let key = self.get_keypair().map_err(|_| sign::Error())?;
        let mut signer = Signer::new(MessageDigest::sha256(), &key)?;
        signer.update(to_sign.as_bytes())?;
        signer.sign_to_vec().map_err(sign::Error::from)
    }

    fn verify(&self, data: &str, signature: &[u8]) -> sign::Result<bool> {
        let key = PKey::from_rsa(Rsa::public_key_from_pem(self.public_key.as_ref())?)?;
        let mut verifier = Verifier::new(MessageDigest::sha256(), &key)?;
        verifier.update(data.as_bytes())?;
        verifier.verify(signature).map_err(sign::Error::from)
    }
}
