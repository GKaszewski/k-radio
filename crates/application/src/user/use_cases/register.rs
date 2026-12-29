use std::sync::Arc;

use domain::errors::DomainError;
use domain::ports::{PasswordHasherPort, UserCommandPort, UserQueryPort};
use domain::user::User;

use crate::errors::ApplicationError;

use super::super::commands::RegisterCommand;

pub struct Deps {
    pub user_command: Arc<dyn UserCommandPort>,
    pub user_query: Arc<dyn UserQueryPort>,
    pub password_hasher: Arc<dyn PasswordHasherPort>,
    pub allow_registration: bool,
}

#[tracing::instrument(skip_all, fields(username = %cmd.username.value()))]
pub async fn execute(cmd: RegisterCommand, deps: &Deps) -> Result<User, ApplicationError> {
    if !is_open(deps.user_query.as_ref(), deps.allow_registration).await? {
        return Err(DomainError::Forbidden("sign-up is closed on this server".into()).into());
    }
    if deps
        .user_query
        .find_by_username(&cmd.username)
        .await?
        .is_some()
    {
        return Err(DomainError::Conflict("username already taken".into()).into());
    }
    if deps.user_query.find_by_email(&cmd.email).await?.is_some() {
        return Err(DomainError::Conflict("email already registered".into()).into());
    }

    let password_hash = deps.password_hasher.hash(&cmd.password)?;
    let user = User::new(cmd.username, cmd.email, password_hash);
    if deps.allow_registration {
        deps.user_command.save(&user).await?;
    } else {
        deps.user_command.save_first(&user).await?;
    }
    Ok(user)
}

pub async fn is_open(
    users: &dyn UserQueryPort,
    allow_registration: bool,
) -> Result<bool, DomainError> {
    Ok(allow_registration || !users.any_exist().await?)
}
