use crate::{
    ap_url,
    applications::Application,
    instance::Instance,
    schema::{application_authorized_followers, application_follows},
    Connection, Error, Result, CONFIG,
};
use activitystreams::{
    activity::{Accept, Follow as FollowAct},
    base::AnyBase,
    iri_string::types::IriString,
    prelude::*,
};
use diesel::{self, ExpressionMethods, QueryDsl, RunQueryDsl};
use presence_common::activity_pub::{
    broadcast,
    inbox::{AsActor, AsObject},
    PUBLIC_VISIBILITY,
};

#[derive(Clone, Queryable, Identifiable)]
#[table_name = "application_authorized_followers"]
pub struct ApplicationAuthorizedFollower {
    pub id: i32,
    pub application_id: i32,
    pub follower_id: String,
}

#[derive(Insertable)]
#[table_name = "application_authorized_followers"]
pub struct NewApplicationAuthorizedFollower {
    pub application_id: i32,
    pub follower_id: String,
}

#[derive(Clone, Queryable, Identifiable, AsChangeset)]
#[table_name = "application_follows"]
#[changeset_options(treat_none_as_null = "true")]
pub struct ApplicationFollow {
    pub id: i32,
    pub application_id: i32,
    pub follower_id: String,
    pub follower_inbox: String,
    pub instance_id: i32,
    pub ap_url: String,
}

#[derive(Insertable)]
#[table_name = "application_follows"]
pub struct NewApplicationFollow {
    pub application_id: i32,
    pub follower_id: String,
    pub follower_inbox: String,
    pub instance_id: i32,
    pub ap_url: String,
}

impl ApplicationAuthorizedFollower {
    pub fn authorize(conn: &Connection, application_id: i32, follower_id: &str) -> Result<Self> {
        if let Ok(existing) = Self::find(conn, application_id, follower_id) {
            return Ok(existing);
        }
        diesel::insert_into(application_authorized_followers::table)
            .values(NewApplicationAuthorizedFollower {
                application_id,
                follower_id: follower_id.to_owned(),
            })
            .execute(conn)?;
        Self::find(conn, application_id, follower_id)
    }

    pub fn find(conn: &Connection, application_id: i32, follower_id: &str) -> Result<Self> {
        application_authorized_followers::table
            .filter(application_authorized_followers::application_id.eq(application_id))
            .filter(application_authorized_followers::follower_id.eq(follower_id))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn is_authorized(conn: &Connection, application_id: i32, follower_id: &str) -> Result<bool> {
        Ok(Self::find(conn, application_id, follower_id).is_ok())
    }
}

impl ApplicationFollow {
    pub fn find(conn: &Connection, application_id: i32, follower_id: &str) -> Result<Self> {
        application_follows::table
            .filter(application_follows::application_id.eq(application_id))
            .filter(application_follows::follower_id.eq(follower_id))
            .first(conn)
            .map_err(Error::from)
    }

    pub fn list_for_application(conn: &Connection, application_id: i32) -> Result<Vec<Self>> {
        application_follows::table
            .filter(application_follows::application_id.eq(application_id))
            .load::<Self>(conn)
            .map_err(Error::from)
    }

    pub fn accept(
        conn: &Connection,
        follower: &Application,
        target: &Application,
        follow: FollowAct,
    ) -> Result<Self> {
        if let Ok(existing) = Self::find(conn, target.id, &follower.ap_url) {
            let accept = existing.build_accept(follower, target, follow)?;
            broadcast(
                target,
                accept,
                vec![follower.clone()],
                CONFIG.proxy().cloned(),
            );
            return Ok(existing);
        }

        diesel::insert_into(application_follows::table)
            .values(NewApplicationFollow {
                application_id: target.id,
                follower_id: follower.ap_url.clone(),
                follower_inbox: follower.inbox_url.clone(),
                instance_id: follower.instance_id,
                ap_url: follow
                    .id_unchecked()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            })
            .execute(conn)?;
        let mut recorded = Self::find(conn, target.id, &follower.ap_url)?;
        if recorded.ap_url.is_empty() {
            recorded.ap_url = ap_url(&format!(
                "{}/application-follows/{}",
                CONFIG.base_url, recorded.id
            ));
            diesel::update(application_follows::table.filter(application_follows::id.eq(recorded.id)))
                .set(application_follows::ap_url.eq(&recorded.ap_url))
                .execute(conn)?;
        }

        let accept = recorded.build_accept(follower, target, follow)?;
        broadcast(
            target,
            accept,
            vec![follower.clone()],
            CONFIG.proxy().cloned(),
        );
        Ok(recorded)
    }

    fn build_accept(
        &self,
        follower: &Application,
        target: &Application,
        follow: FollowAct,
    ) -> Result<Accept> {
        let mut accept = Accept::new(
            target.ap_url.parse::<IriString>()?,
            AnyBase::from_extended(follow)?,
        );
        let accept_id = ap_url(&format!(
            "{}/application-follows/{}/accept",
            CONFIG.base_url.as_str(),
            self.id
        ));
        accept.set_id(accept_id.parse::<IriString>()?);
        accept.set_many_tos(vec![follower.ap_url.parse::<IriString>()?]);
        accept.set_many_ccs(vec![PUBLIC_VISIBILITY.parse::<IriString>()?]);
        Ok(accept)
    }
}

impl Application {
    pub fn authorize_follower(&self, conn: &Connection, follower_id: &str) -> Result<()> {
        ApplicationAuthorizedFollower::authorize(conn, self.id, follower_id)?;
        Ok(())
    }

    pub fn followers(&self, conn: &Connection) -> Result<Vec<ApplicationFollow>> {
        ApplicationFollow::list_for_application(conn, self.id)
    }

    pub fn is_local(&self) -> bool {
        Instance::get_local()
            .map(|instance| self.instance_id == instance.id)
            .unwrap_or(false)
    }
}

impl AsActor<&Connection> for Application {
    fn get_inbox_url(&self) -> String {
        self.inbox_url.clone()
    }

    fn is_local(&self) -> bool {
        Application::is_local(self)
    }
}

impl AsActor<&Connection> for ApplicationFollow {
    fn get_inbox_url(&self) -> String {
        self.follower_inbox.clone()
    }

    fn is_local(&self) -> bool {
        Instance::get_local()
            .map(|instance| self.instance_id == instance.id)
            .unwrap_or(false)
    }
}

impl AsObject<Application, FollowAct, &Connection> for Application {
    type Error = Error;
    type Output = ApplicationFollow;

    fn activity(self, conn: &Connection, actor: Application, id: &str) -> Result<ApplicationFollow> {
        if !self.is_local() {
            return Err(Error::Unauthorized);
        }
        if !ApplicationAuthorizedFollower::is_authorized(conn, self.id, &actor.ap_url)? {
            return Err(Error::Unauthorized);
        }
        let mut follow = FollowAct::new(
            actor.ap_url.parse::<IriString>()?,
            self.ap_url.parse::<IriString>()?,
        );
        follow.set_id(id.parse::<IriString>()?);
        ApplicationFollow::accept(conn, &actor, &self, follow)
    }
}
