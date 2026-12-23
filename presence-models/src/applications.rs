use crate::{
    instance::Instance,
    safe_string::SafeString,
    schema::applications,
    Connection, Error, Result,
};
use activitystreams::{
    actor::{ApActor, Application as AsApplication},
    iri_string::types::IriString,
    prelude::*,
};
use chrono::NaiveDateTime;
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
        let mut application = Self::last(conn)?;
        let instance = Instance::get(conn, application.instance_id)?;
        if application.outbox_url.is_empty() {
            application.outbox_url =
                instance.compute_box(APPLICATION_PREFIX, &application.actor_id, "outbox");
        }
        if application.inbox_url.is_empty() {
            application.inbox_url =
                instance.compute_box(APPLICATION_PREFIX, &application.actor_id, "inbox");
        }
        if application.ap_url.is_empty() {
            application.ap_url = instance.compute_box(APPLICATION_PREFIX, &application.actor_id, "");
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
