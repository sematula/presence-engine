use crate::{
    instance::Instance,
    safe_string::SafeString,
    schema::{organization_domains, organization_members, organizations},
    users::User,
    Connection, Error, Result, CONFIG,
};
use activitystreams::{
    actor::{ApActor, Organization as AsOrganization},
    iri_string::types::IriString,
    prelude::*,
};
use chrono::NaiveDateTime;
use diesel::{self, ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl, SaveChangesDsl};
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

const ORG_PREFIX: &str = "o";

#[derive(Queryable, Identifiable, Clone, AsChangeset, Debug)]
#[changeset_options(treat_none_as_null = "true")]
pub struct Organization {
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
#[table_name = "organizations"]
pub struct NewOrganization {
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

#[derive(Queryable, Identifiable, Clone, Debug)]
pub struct OrganizationMember {
    pub id: i32,
    pub organization_id: i32,
    pub user_id: i32,
    pub is_owner: bool,
}

#[derive(Insertable)]
#[table_name = "organization_members"]
pub struct NewOrganizationMember {
    pub organization_id: i32,
    pub user_id: i32,
    pub is_owner: bool,
}

#[derive(Queryable, Identifiable, Clone, Debug)]
pub struct OrganizationDomain {
    pub id: i32,
    pub organization_id: i32,
    pub hostname: String,
}

#[derive(Insertable)]
#[table_name = "organization_domains"]
pub struct NewOrganizationDomain {
    pub organization_id: i32,
    pub hostname: String,
}

impl Organization {
    pub fn new_local(
        actor_id: String,
        title: String,
        summary: String,
        instance_id: i32,
    ) -> Result<NewOrganization> {
        let (pub_key, priv_key) = sign::gen_keypair();
        let (summary_html, _, _) = md_to_html(&summary, None, false, None);
        let fqn = iri_percent_encode_seg(&actor_id);
        Ok(NewOrganization {
            actor_id,
            title,
            summary,
            instance_id,
            public_key: String::from_utf8(pub_key).or(Err(Error::Signature))?,
            private_key: Some(String::from_utf8(priv_key).or(Err(Error::Signature))?),
            fqn,
            summary_html: SafeString::new(&summary_html),
            ..NewOrganization::default()
        })
    }

    pub fn insert(conn: &Connection, new: NewOrganization) -> Result<Self> {
        diesel::insert_into(organizations::table)
            .values(&new)
            .execute(conn)?;
        let mut org = Self::last(conn)?;
        let instance = Instance::get(conn, org.instance_id)?;
        if org.outbox_url.is_empty() {
            org.outbox_url = instance.compute_box(ORG_PREFIX, &org.actor_id, "outbox");
        }
        if org.inbox_url.is_empty() {
            org.inbox_url = instance.compute_box(ORG_PREFIX, &org.actor_id, "inbox");
        }
        if org.ap_url.is_empty() {
            org.ap_url = instance.compute_box(ORG_PREFIX, &org.actor_id, "");
        }
        if org.fqn.is_empty() {
            org.fqn = iri_percent_encode_seg(&org.actor_id);
        }
        org.save_changes(conn).map_err(Error::from)
    }

    pub fn last(conn: &Connection) -> Result<Self> {
        organizations::table
            .order_by(organizations::id.desc())
            .first(conn)
            .map_err(Error::from)
    }

    pub fn get(conn: &Connection, id: i32) -> Result<Self> {
        organizations::table
            .find(id)
            .first(conn)
            .map_err(Error::from)
    }

    pub fn find_by_fqn(conn: &Connection, fqn: &str) -> Result<Self> {
        organizations::table
            .filter(organizations::fqn.eq(fqn))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn find_by_hostname(conn: &Connection, hostname: &str) -> Result<Self> {
        let hostname = hostname.split(':').next().unwrap_or(hostname).to_lowercase();
        let org_id = organization_domains::table
            .filter(organization_domains::hostname.eq(hostname))
            .select(organization_domains::organization_id)
            .first::<i32>(conn)
            .optional()?
            .ok_or(Error::NotFound)?;
        Self::get(conn, org_id)
    }

    pub fn list_local(conn: &Connection) -> Result<Vec<Self>> {
        organizations::table
            .filter(organizations::instance_id.eq(Instance::get_local()?.id))
            .order(organizations::title.asc())
            .load(conn)
            .map_err(Error::from)
    }

    pub fn find_for_member(conn: &Connection, user: &User) -> Result<Vec<Self>> {
        let ids = organization_members::table
            .filter(organization_members::user_id.eq(user.id))
            .select(organization_members::organization_id);
        organizations::table
            .filter(organizations::id.eq_any(ids))
            .load(conn)
            .map_err(Error::from)
    }

    pub fn add_member(
        conn: &Connection,
        organization_id: i32,
        user_id: i32,
        is_owner: bool,
    ) -> Result<()> {
        diesel::insert_into(organization_members::table)
            .values(NewOrganizationMember {
                organization_id,
                user_id,
                is_owner,
            })
            .execute(conn)?;
        Ok(())
    }

    pub fn is_member(&self, conn: &Connection, user: &User) -> Result<bool> {
        organization_members::table
            .filter(organization_members::organization_id.eq(self.id))
            .filter(organization_members::user_id.eq(user.id))
            .first::<OrganizationMember>(conn)
            .optional()
            .map(|row| row.is_some())
            .map_err(Error::from)
    }

    pub fn list_members(&self, conn: &Connection) -> Result<Vec<User>> {
        let ids = organization_members::table
            .filter(organization_members::organization_id.eq(self.id))
            .select(organization_members::user_id);
        crate::schema::users::table
            .filter(crate::schema::users::id.eq_any(ids))
            .load(conn)
            .map_err(Error::from)
    }

    pub fn add_domain(&self, conn: &Connection, hostname: String) -> Result<()> {
        let hostname = hostname
            .split(':')
            .next()
            .unwrap_or(&hostname)
            .trim()
            .to_lowercase();
        diesel::insert_into(organization_domains::table)
            .values(NewOrganizationDomain {
                organization_id: self.id,
                hostname,
            })
            .execute(conn)?;
        Ok(())
    }

    pub fn list_domains(&self, conn: &Connection) -> Result<Vec<OrganizationDomain>> {
        organization_domains::table
            .filter(organization_domains::organization_id.eq(self.id))
            .load(conn)
            .map_err(Error::from)
    }

    pub fn to_activity(&self) -> Result<serde_json::Value> {
        let mut org = ApActor::new(self.inbox_url.parse()?, AsOrganization::new());
        org.set_id(self.ap_url.parse::<IriString>()?);
        org.set_preferred_username(iri_percent_encode_seg(&self.actor_id));
        org.set_name(self.title.clone());
        org.set_outbox(self.outbox_url.parse()?);
        org.set_summary(self.summary_html.to_string());
        serde_json::to_value(org).map_err(|_| Error::SerDe)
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

impl presence_common::activity_pub::sign::Signer for Organization {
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

pub fn hostname_from_host(host: &str) -> String {
    host.split(':').next().unwrap_or(host).trim().to_lowercase()
}

pub fn org_for_host(conn: &Connection, host: &str) -> Option<Organization> {
    let hostname = hostname_from_host(host);
    if hostname.is_empty() {
        return None;
    }
    if let Ok(local) = Instance::get_local() {
        if hostname == hostname_from_host(&local.public_domain)
            || hostname == hostname_from_host(CONFIG.base_url.as_str())
        {
            return None;
        }
    }
    Organization::find_by_hostname(conn, &hostname).ok()
}

pub fn content_visible_on_host(
    conn: &Connection,
    host: &str,
    organization_id: Option<i32>,
) -> bool {
    match org_for_host(conn, host) {
        Some(org) => organization_id == Some(org.id),
        None => true,
    }
}
