use application::user::commands::{ChangePasswordCommand, LoginCommand, RegisterCommand};
use domain::user::{Email, User, UserId, Username};

use crate::errors::ApiValidationError;
use crate::requests::{ChangePasswordRequest, LoginRequest, RegisterRequest};
use crate::responses::UserResponse;

const SHORTEST_PASSWORD: usize = 8;

impl RegisterRequest {
    pub fn into_command(self) -> Result<RegisterCommand, ApiValidationError> {
        Ok(RegisterCommand {
            username: Username::new(self.username)?,
            email: Email::new(self.email)?,
            password: long_enough(self.password)?,
        })
    }
}

impl LoginRequest {
    pub fn into_command(self) -> LoginCommand {
        LoginCommand {
            identifier: self.identifier,
            password: self.password,
        }
    }
}

impl ChangePasswordRequest {
    pub fn into_command(
        self,
        user_id: UserId,
    ) -> Result<ChangePasswordCommand, ApiValidationError> {
        Ok(ChangePasswordCommand {
            user_id,
            current_password: self.current_password,
            new_password: long_enough(self.new_password)?,
        })
    }
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id().value(),
            username: user.username().value().to_string(),
            email: user.email().value().to_string(),
        }
    }
}

fn long_enough(password: String) -> Result<String, ApiValidationError> {
    if password.chars().count() < SHORTEST_PASSWORD {
        return Err(ApiValidationError::Invalid(format!(
            "a password needs at least {SHORTEST_PASSWORD} characters"
        )));
    }
    Ok(password)
}
