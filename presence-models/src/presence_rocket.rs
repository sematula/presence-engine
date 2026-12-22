pub use self::module::PresenceRocket;

#[cfg(not(test))]
mod module {
    use crate::{i18n::I18n, search, users};
    use rocket::{
        request::{FlashMessage, FromRequest, Outcome, Request},
        State,
    };
    use rocket::outcome::try_outcome;
    use scheduled_thread_pool::ScheduledThreadPool;
    use std::sync::Arc;

    /// Common context needed by most routes and operations on models
    pub struct PresenceRocket {
        pub intl: I18n,
        pub user: Option<users::User>,
        pub searcher: Arc<search::Searcher>,
        pub worker: Arc<ScheduledThreadPool>,
        pub flash_msg: Option<(String, String)>,
    }

    #[rocket::async_trait]
    impl<'r> FromRequest<'r> for PresenceRocket {
        type Error = ();

        async fn from_request(request: &'r Request<'_>) -> Outcome<PresenceRocket, ()> {
            let intl = try_outcome!(request.guard::<I18n>().await);
            let user = request.guard::<users::User>().await.succeeded();
            let worker = try_outcome!(
                request
                    .guard::<&State<Arc<ScheduledThreadPool>>>()
                    .await
            );
            let searcher =
                try_outcome!(request.guard::<&State<Arc<search::Searcher>>>().await);
            let flash_msg = request
                .guard::<FlashMessage<'_>>()
                .await
                .succeeded()
                .map(|f| (f.kind().to_string(), f.message().to_string()));
            Outcome::Success(PresenceRocket {
                intl,
                user,
                flash_msg,
                worker: worker.inner().clone(),
                searcher: searcher.inner().clone(),
            })
        }
    }
}

#[cfg(test)]
mod module {
    use crate::{search, users};
    use rocket::{
        request::{FromRequest, Outcome, Request},
        State,
    };
    use rocket::outcome::try_outcome;
    use scheduled_thread_pool::ScheduledThreadPool;
    use std::sync::Arc;

    /// Common context needed by most routes and operations on models
    pub struct PresenceRocket {
        pub user: Option<users::User>,
        pub searcher: Arc<search::Searcher>,
        pub worker: Arc<ScheduledThreadPool>,
    }

    #[rocket::async_trait]
    impl<'r> FromRequest<'r> for PresenceRocket {
        type Error = ();

        async fn from_request(request: &'r Request<'_>) -> Outcome<PresenceRocket, ()> {
            let user = request.guard::<users::User>().await.succeeded();
            let worker = try_outcome!(
                request
                    .guard::<&State<Arc<ScheduledThreadPool>>>()
                    .await
            );
            let searcher =
                try_outcome!(request.guard::<&State<Arc<search::Searcher>>>().await);
            Outcome::Success(PresenceRocket {
                user,
                worker: worker.inner().clone(),
                searcher: searcher.inner().clone(),
            })
        }
    }
}
