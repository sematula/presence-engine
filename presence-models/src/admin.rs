use crate::users::User;

/// Wrapper around User for pages exclusively reserved to admins.
pub struct Admin(pub User);

/// Same as `Admin` but it is not exclusive to admins.
pub struct InclusiveAdmin(pub User);

/// Same as `Admin` but for moderators.
pub struct Moderator(pub User);
