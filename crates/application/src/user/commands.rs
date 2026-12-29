use domain::user::{Email, UserId, Username};

pub struct RegisterCommand {
    pub username: Username,
    pub email: Email,
    pub password: String,
}

pub struct LoginCommand {
    pub identifier: String,
    pub password: String,
}

pub struct ChangePasswordCommand {
    pub user_id: UserId,
    pub current_password: String,
    pub new_password: String,
}
